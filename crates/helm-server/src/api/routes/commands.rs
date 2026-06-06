//! Bulk command dispatch — issue the same command to many devices in one
//! REST call. Each device gets its own row in `helm.commands` with its own
//! signature and outbox entry; the response carries per-device results so
//! the caller knows exactly which dispatches succeeded.
//!
//! Why a dedicated endpoint instead of looping on the frontend:
//!   - 50 devices = 50 RTTs from the dashboard; one POST is ~50x faster.
//!   - Per-device failures (device not in tenant, etc.) don't fail the
//!     batch; each result is independent.
//!   - A single audit_log entry per device, written in the same tx as the
//!     command row, keeps the chain consistent.

use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::crypto::signing;
use crate::storage::devices as devices_repo;
use crate::AppState;
use axum::{
    extract::{Extension, State},
    routing::post,
    Json, Router,
};
use helm_core::{DeviceId, TenantId};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/bulk", post(bulk))
}

pub const ALLOWED_KINDS: &[&str] = &[
    "reboot",
    "shutdown",
    "restart_service",
    "clear_tmp",
    "update_agent",
    "rotate_cert",
    "run_script",
    "collect_diagnostics",
];

const MAX_DEVICES_PER_BATCH: usize = 500;

/// For `update_agent`, build the command payload from the server's binary store
/// (ADR-0005) so the device receives the authentic sha256 / size / signature —
/// never client-supplied values. The caller only chooses `{version, arch}`; the
/// command signature then covers the server-built payload. Returns the resolved
/// payload unchanged for every other command kind.
pub(crate) async fn resolve_payload(
    state: &AppState,
    kind: &str,
    client_payload: &serde_json::Value,
) -> ApiResult<serde_json::Value> {
    if kind != "update_agent" {
        return Ok(client_payload.clone());
    }
    let field = |k: &str| {
        client_payload
            .get(k)
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    };
    let version = field("version")
        .ok_or_else(|| ApiError::BadRequest("update_agent: payload.version required".into()))?;
    let arch = field("arch")
        .ok_or_else(|| ApiError::BadRequest("update_agent: payload.arch required".into()))?;

    let row = crate::storage::agent_binaries::get(&state.db, &version, &arch)
        .await
        .map_err(|e| ApiError::Internal(anyhow::anyhow!("db: {e}")))?
        .ok_or_else(|| {
            ApiError::BadRequest(format!("no agent binary {version} published for {arch}"))
        })?;

    Ok(build_update_payload(&row))
}

/// Build the `update_agent` command payload from a stored binary row. The field
/// names + types are the server↔agent wire contract (see the agent's
/// `commands::update::UpdatePayload`): a renamed field here silently breaks the
/// agent, so this is pinned by a unit test.
fn build_update_payload(row: &crate::storage::agent_binaries::AgentBinaryRow) -> serde_json::Value {
    serde_json::json!({
        "version": row.version,
        "arch": row.arch,
        "sha256": row.sha256,
        "size": row.size_bytes,
        "signature": hex::encode(&row.signature),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::agent_binaries::AgentBinaryRow;

    #[test]
    fn update_payload_matches_the_agent_contract() {
        let row = AgentBinaryRow {
            id: Uuid::now_v7(),
            version: "0.2.0".into(),
            arch: "aarch64-unknown-linux-gnu".into(),
            sha256: "a".repeat(64),
            size_bytes: 4096,
            signature: vec![0xde, 0xad, 0xbe, 0xef],
            uploaded_by: None,
            created_at: chrono::Utc::now(),
        };
        let p = build_update_payload(&row);
        assert_eq!(p["version"], "0.2.0");
        assert_eq!(p["arch"], "aarch64-unknown-linux-gnu");
        assert_eq!(p["sha256"], "a".repeat(64));
        assert_eq!(p["size"], 4096);
        assert_eq!(p["signature"], "deadbeef"); // hex-encoded, as the agent decodes
    }
}

#[derive(Deserialize, ToSchema)]
pub struct BulkCommandReq {
    pub device_ids: Vec<Uuid>,
    pub kind: String,
    #[serde(default)]
    #[schema(value_type = Object)]
    pub payload: serde_json::Value,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: i64,
}
fn default_timeout() -> i64 {
    60
}

#[derive(Serialize, ToSchema)]
pub struct BulkResult {
    pub device_id: Uuid,
    /// Present on success.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<Uuid>,
    /// Present on failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct BulkCommandResp {
    pub queued: usize,
    pub failed: usize,
    pub results: Vec<BulkResult>,
}

#[utoipa::path(
    post, path = "/api/v1/commands/bulk",
    request_body = BulkCommandReq,
    responses(
        (status = 200, body = BulkCommandResp),
        (status = 400, description = "Empty list, unknown kind, oversize batch, bad timeout"),
        (status = 403, description = "Caller is not operator/admin/owner")
    ),
    security(("bearer" = []))
)]
#[tracing::instrument(
    name = "commands.bulk",
    skip_all,
    fields(command.kind = %req.kind, device.count = req.device_ids.len())
)]
pub async fn bulk(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(req): Json<BulkCommandReq>,
) -> ApiResult<Json<BulkCommandResp>> {
    let role = Role::parse(&ctx.role).ok_or(ApiError::Forbidden)?;
    if !role.can_issue_commands() {
        return Err(ApiError::Forbidden);
    }
    if req.device_ids.is_empty() {
        return Err(ApiError::BadRequest("device_ids must not be empty".into()));
    }
    if req.device_ids.len() > MAX_DEVICES_PER_BATCH {
        return Err(ApiError::BadRequest(format!(
            "batch size {} exceeds limit of {MAX_DEVICES_PER_BATCH}",
            req.device_ids.len()
        )));
    }
    if !ALLOWED_KINDS.contains(&req.kind.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "unknown command kind: {}",
            req.kind
        )));
    }
    if req.timeout_seconds < 1 || req.timeout_seconds > 3600 {
        return Err(ApiError::BadRequest(
            "timeout_seconds must be between 1 and 3600".into(),
        ));
    }

    // Dedup device_ids while preserving order — typo + retry shouldn't
    // double-fire on the same Pi.
    let mut seen = std::collections::HashSet::with_capacity(req.device_ids.len());
    let device_ids: Vec<Uuid> = req
        .device_ids
        .into_iter()
        .filter(|id| seen.insert(*id))
        .collect();

    // For update_agent, the server fills the payload from its binary store; the
    // resolved payload is identical for every device in the batch (same build).
    let payload = resolve_payload(&state, &req.kind, &req.payload).await?;
    let payload_bytes = serde_json::to_vec(&payload)
        .map_err(|e| ApiError::Internal(anyhow::anyhow!("payload serialize: {e}")))?;

    let mut results: Vec<BulkResult> = Vec::with_capacity(device_ids.len());
    let mut queued = 0usize;
    let mut failed = 0usize;

    for device_id in device_ids {
        match dispatch_one(
            &state,
            &ctx,
            device_id,
            &req.kind,
            &payload,
            &payload_bytes,
            req.timeout_seconds,
        )
        .await
        {
            Ok(command_id) => {
                queued += 1;
                results.push(BulkResult {
                    device_id,
                    command_id: Some(command_id),
                    error: None,
                });
            }
            Err(e) => {
                failed += 1;
                results.push(BulkResult {
                    device_id,
                    command_id: None,
                    error: Some(e.to_string()),
                });
            }
        }
    }

    Ok(Json(BulkCommandResp {
        queued,
        failed,
        results,
    }))
}

/// Mirror of the per-device single-issue flow in devices::issue_command, in
/// its own tx so a single bad device doesn't poison the batch.
#[tracing::instrument(
    name = "commands.dispatch_one",
    skip_all,
    fields(device.id = %device_id, command.kind = %kind)
)]
async fn dispatch_one(
    state: &AppState,
    ctx: &AuthCtx,
    device_id: Uuid,
    kind: &str,
    payload: &serde_json::Value,
    payload_bytes: &[u8],
    timeout_seconds: i64,
) -> anyhow::Result<Uuid> {
    let _device = devices_repo::get(
        &state.db,
        TenantId::from_uuid(ctx.tenant_id),
        DeviceId::from_uuid(device_id),
    )
    .await?
    .ok_or_else(|| anyhow::anyhow!("device not in tenant"))?;

    let command_id = Uuid::now_v7();
    let now = chrono::Utc::now();
    let timeout_at = now + chrono::Duration::seconds(timeout_seconds);

    let canonical = signing::canonical_command_bytes(
        &command_id.to_string(),
        kind,
        payload_bytes,
        timeout_at.timestamp(),
    );
    let signature = state.signer.sign(&canonical);

    let mut tx = state.db.begin().await?;
    sqlx::query(
        r#"INSERT INTO helm.commands
            (id, tenant_id, device_id, issued_by, kind, payload, signature,
             signed_at, status, timeout_at)
            VALUES ($1, $2, $3, $4, $5::helm.command_kind, $6, $7,
                    $8, 'pending', $9)"#,
    )
    .bind(command_id)
    .bind(ctx.tenant_id)
    .bind(device_id)
    .bind(ctx.user_id)
    .bind(kind)
    .bind(payload)
    .bind(signature.to_bytes().as_slice())
    .bind(now)
    .bind(timeout_at)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"INSERT INTO helm_internal.command_outbox (command_id, device_id)
              VALUES ($1, $2)
           ON CONFLICT DO NOTHING"#,
    )
    .bind(command_id)
    .bind(device_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"INSERT INTO helm.audit_log
            (tenant_id, actor_user_id, action, target_type, target_id, payload)
            VALUES ($1, $2, 'command_issued', 'device', $3, $4)"#,
    )
    .bind(ctx.tenant_id)
    .bind(ctx.user_id)
    .bind(device_id)
    .bind(serde_json::json!({
        "command_id": command_id,
        "kind": kind,
        "bulk": true,
    }))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(command_id)
}
