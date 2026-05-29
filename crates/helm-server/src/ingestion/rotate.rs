//! Certificate rotation handler.
//!
//! Re-signs a CSR for a device that is **already authenticated** over mTLS.
//! The caller has been resolved to `(tenant_id, device_id)` by
//! `identify::identify` from its current client cert, so possession of a valid
//! cert is the authority — no enrollment token is consumed. The device is
//! atomically rebound to the new fingerprint and the rotation is audited.
//!
//! Split from the gRPC plumbing (like `enroll::handle`) so the integration
//! suite can drive the full server-side path against a real Postgres + CA.

use crate::ingestion::enroll::cert_fingerprint;
use crate::storage;
use crate::AppState;
use helm_proto::v1::{RotateCertRequest, RotateCertResponse};
use uuid::Uuid;

pub async fn handle(
    state: &AppState,
    tenant_id: Uuid,
    device_id: Uuid,
    req: RotateCertRequest,
) -> anyhow::Result<RotateCertResponse> {
    if req.csr_pem.is_empty() {
        anyhow::bail!("csr_pem required");
    }

    let csr_pem = std::str::from_utf8(&req.csr_pem)?;
    let validity_days = state.cfg.device_cert_validity_days;
    let cert_pem = state.ca.sign_csr(csr_pem, validity_days)?;

    let fingerprint = cert_fingerprint(&cert_pem)?;
    let expires_at = chrono::Utc::now() + chrono::Duration::days(validity_days as i64);

    // Rebind the device to the new fingerprint. Scoped to (tenant, id) so a
    // device can only rotate its own cert; fails closed if it was
    // decommissioned between the handshake and now.
    let updated =
        storage::devices::update_cert(&state.db, tenant_id, device_id, &fingerprint, expires_at)
            .await?;
    if !updated {
        anyhow::bail!("device not found or decommissioned");
    }

    // Audit (append-only, hash-chained by trigger). No human actor: the agent
    // rotates autonomously, so actor_user_id is NULL.
    sqlx::query(
        r#"INSERT INTO helm.audit_log
            (tenant_id, action, target_type, target_id, payload)
            VALUES ($1, 'cert_rotated', 'device', $2, $3)"#,
    )
    .bind(tenant_id)
    .bind(device_id)
    .bind(serde_json::json!({
        "cert_fingerprint": fingerprint,
        "expires_at": expires_at.to_rfc3339(),
        "agent_version": req.agent_version,
    }))
    .execute(&state.db)
    .await?;

    tracing::info!(%device_id, fingerprint = %fingerprint, "cert rotated");

    Ok(RotateCertResponse {
        cert_pem: cert_pem.into_bytes(),
        ca_bundle_pem: state.ca.cert_pem.clone().into_bytes(),
        valid_for_seconds: (validity_days as i64) * 86_400,
    })
}
