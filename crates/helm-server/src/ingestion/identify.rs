//! Identify the device behind an incoming Stream RPC.
//!
//! Two paths:
//!   - mTLS: parse the client cert fingerprint, lookup device.
//!   - Insecure (dev): read `x-helm-tenant` and `x-helm-hostname` metadata
//!     and upsert by hostname. **Dev/CI only.**

use crate::storage;
use crate::AppState;
use tonic::metadata::MetadataMap;
use tonic::Extensions;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Identity {
    pub device_id: Uuid,
    pub tenant_id: Uuid,
}

pub async fn identify(
    state: &AppState,
    metadata: &MetadataMap,
    extensions: &Extensions,
) -> Result<Identity, tonic::Status> {
    if state.cfg.insecure {
        return identify_insecure(state, metadata).await;
    }

    let peer = extensions
        .get::<tonic::transport::server::TlsConnectInfo<tonic::transport::server::TcpConnectInfo>>()
        .and_then(|ti| ti.peer_certs());

    let cert = peer
        .as_ref()
        .and_then(|certs| certs.first())
        .ok_or_else(|| tonic::Status::unauthenticated("client cert required"))?;

    let fp = fingerprint_der(cert.as_ref());
    let row = storage::devices::find_by_cert_fingerprint(&state.db, &fp)
        .await
        .map_err(|e| tonic::Status::internal(format!("db: {e}")))?;
    let (device_id, tenant_id) =
        row.ok_or_else(|| tonic::Status::unauthenticated("unknown device certificate"))?;
    Ok(Identity {
        device_id,
        tenant_id,
    })
}

async fn identify_insecure(state: &AppState, md: &MetadataMap) -> Result<Identity, tonic::Status> {
    let tenant_slug = md
        .get("x-helm-tenant")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("dev");
    let hostname = md
        .get("x-helm-hostname")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| tonic::Status::unauthenticated("x-helm-hostname header required"))?;

    let tenant_id: Uuid = sqlx::query_scalar("SELECT id FROM helm.tenants WHERE slug = $1")
        .bind(tenant_slug)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| tonic::Status::internal(format!("db: {e}")))?
        .ok_or_else(|| tonic::Status::unauthenticated(format!("unknown tenant {tenant_slug}")))?;

    let device_id = storage::devices::upsert_by_hostname(&state.db, tenant_id, hostname, None)
        .await
        .map_err(|e| tonic::Status::internal(format!("db: {e}")))?;

    Ok(Identity {
        device_id,
        tenant_id,
    })
}

fn fingerprint_der(der: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let h: [u8; 32] = Sha256::digest(der).into();
    h.iter().map(|b| format!("{b:02x}")).collect()
}
