//! gRPC ingestion gateway. Holds bidirectional streams from agents.

// `enroll` is public so the integration suite can drive the full
// server-side enrollment path (token claim → CSR signing → device
// insert → token binding) against a real Postgres + CA without standing
// up a gRPC listener. The `AgentService::enroll` impl below is a thin
// wrapper over `enroll::handle`.
pub mod enroll;
mod identify;
pub mod ratelimit;
pub mod rotate;
mod stream;

use crate::AppState;
use tonic::transport::{Certificate, Identity, Server, ServerTlsConfig};

use helm_proto::v1::agent_service_server::AgentServiceServer;

pub async fn serve(state: AppState) -> anyhow::Result<()> {
    let addr = state.cfg.grpc_bind.parse()?;
    tracing::info!(bind = %addr, insecure = state.cfg.insecure, "grpc listening");

    let mut builder = Server::builder();

    if state.cfg.insecure {
        tracing::warn!(
            "running gRPC in INSECURE mode — plain HTTP/2 + header identity. Dev/CI only; \
             put real deployments behind a private network."
        );
    } else {
        // rustls 0.23 won't auto-pick a provider when more than one is in the
        // dependency graph (we pull both ring via tonic's `tls-ring` and
        // aws-lc-rs via rustls defaults). Install ring explicitly before any
        // TLS config is built, or the first handshake panics. Idempotent.
        let _ = rustls::crypto::ring::default_provider().install_default();

        // mTLS: present our CA-signed leaf, and require + verify a client cert
        // signed by the same CA. `identify::identify` then maps the verified
        // peer cert's fingerprint to a device row.
        builder = builder.tls_config(server_tls(&state)?)?;
        tracing::info!("grpc mTLS enabled — client certificate required");
    }

    if state.ratelimit.is_enabled() {
        tracing::info!(
            burst = state.cfg.grpc_rate_limit_burst,
            per_sec = state.cfg.grpc_rate_limit_per_sec,
            "per-device ingestion rate limiting enabled"
        );
    }

    // On shutdown, stop accepting new connections and let active streams drain.
    // The stream handlers themselves observe `state.shutdown` and end, so open
    // connections close rather than hang until the grace deadline.
    let shutdown = state.shutdown.clone();
    builder
        .add_service(AgentServiceServer::new(AgentSvc::new(state)))
        .serve_with_shutdown(addr, async move { shutdown.cancelled().await })
        .await?;
    tracing::info!("grpc server stopped");
    Ok(())
}

/// Build the gRPC server's TLS config from the on-disk identity + CA. Pulled
/// out so the integration suite can exercise the same construction.
pub fn server_tls(state: &AppState) -> anyhow::Result<ServerTlsConfig> {
    let read = |p: &std::path::Path| {
        std::fs::read(p).map_err(|e| anyhow::anyhow!("read {}: {e}", p.display()))
    };
    let cert = read(&state.cfg.tls_cert_path)?;
    let key = read(&state.cfg.tls_key_path)?;
    let ca = read(&state.cfg.ca_cert_path)?;
    Ok(ServerTlsConfig::new()
        .identity(Identity::from_pem(cert, key))
        .client_ca_root(Certificate::from_pem(ca)))
}

#[derive(Clone)]
pub struct AgentSvc {
    state: AppState,
}

impl AgentSvc {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }
}

use std::pin::Pin;
use tonic::{Request, Response, Status, Streaming};

use helm_proto::v1::{
    agent_service_server::AgentService, AgentMessage, EnrollRequest, EnrollResponse,
    RotateCertRequest, RotateCertResponse, ServerMessage,
};

#[tonic::async_trait]
impl AgentService for AgentSvc {
    async fn enroll(
        &self,
        req: Request<EnrollRequest>,
    ) -> Result<Response<EnrollResponse>, Status> {
        let req = req.into_inner();
        // No device identity yet (that's what enrollment establishes), so key
        // the limiter by the claimed hostname to cap a token-guessing or
        // retry storm from one source.
        if !self
            .state
            .ratelimit
            .check(&format!("enroll:{}", req.hostname))
        {
            return Err(Status::resource_exhausted("enrollment rate limit exceeded"));
        }
        enroll::handle(&self.state, req)
            .await
            .map(Response::new)
            .map_err(|e| {
                tracing::warn!(error = %e, "enroll failed");
                Status::invalid_argument(e.to_string())
            })
    }

    async fn rotate_cert(
        &self,
        request: Request<RotateCertRequest>,
    ) -> Result<Response<RotateCertResponse>, Status> {
        // Identify the caller the same way Stream does — by its current mTLS
        // client cert (or dev headers in insecure mode). Rotation is only
        // meaningful for a cert-identified device, so this fails closed if the
        // peer can't be resolved to a device row.
        let (metadata, extensions, req) = request.into_parts();
        let identity = identify::identify(&self.state, &metadata, &extensions).await?;
        if !self
            .state
            .ratelimit
            .check(&format!("device:{}", identity.device_id))
        {
            return Err(Status::resource_exhausted("rate limit exceeded"));
        }
        rotate::handle(&self.state, identity.tenant_id, identity.device_id, req)
            .await
            .map(Response::new)
            .map_err(|e| {
                tracing::warn!(error = %e, "rotate_cert failed");
                Status::invalid_argument(e.to_string())
            })
    }

    type StreamStream =
        Pin<Box<dyn tokio_stream::Stream<Item = Result<ServerMessage, Status>> + Send>>;

    async fn stream(
        &self,
        request: Request<Streaming<AgentMessage>>,
    ) -> Result<Response<Self::StreamStream>, Status> {
        let (metadata, extensions, inbound) = request.into_parts();
        let identity = identify::identify(&self.state, &metadata, &extensions).await?;
        // Cap a device that's stuck reconnecting in a hot loop. Shares the
        // bucket with RotateCert under the same `device:` key.
        if !self
            .state
            .ratelimit
            .check(&format!("device:{}", identity.device_id))
        {
            return Err(Status::resource_exhausted("rate limit exceeded"));
        }
        let out = stream::handle(self.state.clone(), identity, inbound).await;
        Ok(Response::new(Box::pin(out)))
    }
}
