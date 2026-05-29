//! gRPC ingestion gateway. Holds bidirectional streams from agents.

// `enroll` is public so the integration suite can drive the full
// server-side enrollment path (token claim → CSR signing → device
// insert → token binding) against a real Postgres + CA without standing
// up a gRPC listener. The `AgentService::enroll` impl below is a thin
// wrapper over `enroll::handle`.
pub mod enroll;
mod identify;
mod stream;

use crate::AppState;
use tonic::transport::Server;

use helm_proto::v1::agent_service_server::AgentServiceServer;

pub async fn serve(state: AppState) -> anyhow::Result<()> {
    let addr = state.cfg.grpc_bind.parse()?;
    tracing::info!(bind = %addr, insecure = state.cfg.insecure, "grpc listening");

    let svc = AgentSvc {
        state: state.clone(),
    };

    let mut builder = Server::builder();

    // For now we ship insecure plain HTTP/2 — mTLS will be added in a follow-up
    // commit. Production deployments should put this behind a TLS-terminating
    // proxy with client-cert verification (e.g. Envoy, nginx).
    if !state.cfg.insecure {
        tracing::warn!(
            "running gRPC without server-side TLS (use a TLS-terminating proxy in prod)"
        );
    }

    builder
        .add_service(AgentServiceServer::new(svc))
        .serve(addr)
        .await?;
    Ok(())
}

#[derive(Clone)]
pub struct AgentSvc {
    state: AppState,
}

use std::pin::Pin;
use tonic::{Request, Response, Status, Streaming};

use helm_proto::v1::{
    agent_service_server::AgentService, AgentMessage, EnrollRequest, EnrollResponse, ServerMessage,
};

#[tonic::async_trait]
impl AgentService for AgentSvc {
    async fn enroll(
        &self,
        req: Request<EnrollRequest>,
    ) -> Result<Response<EnrollResponse>, Status> {
        enroll::handle(&self.state, req.into_inner())
            .await
            .map(Response::new)
            .map_err(|e| {
                tracing::warn!(error = %e, "enroll failed");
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
        let out = stream::handle(self.state.clone(), identity, inbound).await;
        Ok(Response::new(Box::pin(out)))
    }
}
