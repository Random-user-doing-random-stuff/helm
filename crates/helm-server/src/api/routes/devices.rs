use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::crypto::signing;
use crate::storage::devices;
use crate::AppState;
use axum::{
    extract::{Extension, Path, State},
    routing::{get, post},
    Json, Router,
};
use helm_core::{DeviceId, TenantId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Auth middleware is applied at the parent router (see api/mod.rs).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/{id}", get(get_one))
        .route("/{id}/commands", post(issue_command))
}

#[derive(Serialize)]
pub struct DeviceDto {
    pub id: Uuid,
    pub hostname: String,
    pub status: String,
    pub last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    pub agent_version: Option<String>,
    pub tags: serde_json::Value,
}

pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<Vec<DeviceDto>>> {
    let rows = devices::list_for_tenant(&state.db, TenantId::from_uuid(ctx.tenant_id)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| DeviceDto {
                id: r.id,
                hostname: r.hostname,
                status: r.status,
                last_seen_at: r.last_seen_at,
                agent_version: r.agent_version,
                tags: r.tags,
            })
            .collect(),
    ))
}

pub async fn get_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DeviceDto>> {
    let row = devices::get(
        &state.db,
        TenantId::from_uuid(ctx.tenant_id),
        DeviceId::from_uuid(id),
    )
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(DeviceDto {
        id: row.id,
        hostname: row.hostname,
        status: row.status,
        last_seen_at: row.last_seen_at,
        agent_version: row.agent_version,
        tags: row.tags,
    }))
}

// ── POST /devices/:id/commands ──────────────────────────────────────────────

#[derive(Deserialize)]
pub struct IssueCommandReq {
    pub kind: String,
    #[serde(default)]
    pub payload: serde_json::Value,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: i64,
    pub idempotency_key: Option<String>,
}

fn default_timeout() -> i64 {
    60
}

#[derive(Serialize)]
pub struct IssueCommandResp {
    pub command_id: Uuid,
    pub status: &'static str,
}

const ALLOWED_KINDS: &[&str] = &[
    "reboot",
    "shutdown",
    "restart_service",
    "clear_tmp",
    "update_agent",
    "rotate_cert",
    "run_script",
    "collect_diagnostics",
];

pub async fn issue_command(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(device_id): Path<Uuid>,
    Json(req): Json<IssueCommandReq>,
) -> ApiResult<Json<IssueCommandResp>> {
    let role = Role::parse(&ctx.role).ok_or(ApiError::Forbidden)?;
    if !role.can_issue_commands() {
        return Err(ApiError::Forbidden);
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

    // Verify device belongs to tenant.
    let _device = devices::get(
        &state.db,
        TenantId::from_uuid(ctx.tenant_id),
        DeviceId::from_uuid(device_id),
    )
    .await?
    .ok_or(ApiError::NotFound)?;

    let command_id = Uuid::now_v7();
    let now = chrono::Utc::now();
    let timeout_at = now + chrono::Duration::seconds(req.timeout_seconds);

    let payload_bytes = serde_json::to_vec(&req.payload).unwrap_or_else(|_| b"{}".to_vec());

    let canonical = signing::canonical_command_bytes(
        &command_id.to_string(),
        &req.kind,
        &payload_bytes,
        timeout_at.timestamp(),
    );
    let signature = state.signer.sign(&canonical);

    // Persist command + outbox + audit, in one transaction.
    let mut tx = state.db.begin().await?;

    sqlx::query(
        r#"INSERT INTO helm.commands
            (id, tenant_id, device_id, issued_by, kind, payload, signature,
             signed_at, status, timeout_at, idempotency_key)
            VALUES ($1, $2, $3, $4, $5::helm.command_kind, $6, $7,
                    $8, 'pending', $9, $10)
           ON CONFLICT (tenant_id, idempotency_key) DO NOTHING"#,
    )
    .bind(command_id)
    .bind(ctx.tenant_id)
    .bind(device_id)
    .bind(ctx.user_id)
    .bind(&req.kind)
    .bind(&req.payload)
    .bind(signature.to_bytes().as_slice())
    .bind(now)
    .bind(timeout_at)
    .bind(req.idempotency_key.as_deref())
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
        "kind": req.kind,
    }))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(IssueCommandResp {
        command_id,
        status: "queued",
    }))
}
