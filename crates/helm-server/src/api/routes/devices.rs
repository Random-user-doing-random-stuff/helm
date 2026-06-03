use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::crypto::signing;
use crate::storage::{commands as commands_repo, devices, metrics as metrics_repo};
use crate::AppState;
use axum::{
    extract::{Extension, Path, Query, State},
    routing::get,
    Json, Router,
};
use helm_core::{DeviceId, TenantId};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

// Auth middleware is applied at the parent router (see api/mod.rs).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/{id}", get(get_one))
        .route("/{id}/commands", get(list_commands).post(issue_command))
        .route("/{id}/metrics", get(list_metrics))
}

/// A device known to the fleet.
#[derive(Serialize, ToSchema)]
pub struct DeviceDto {
    /// Stable UUID. Used in URLs.
    pub id: Uuid,
    pub hostname: String,
    /// One of `pending | online | degraded | critical | offline | decommissioned`.
    pub status: String,
    pub last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    pub agent_version: Option<String>,
    /// Free-form key/value labels for selection rules.
    #[schema(value_type = Object)]
    pub tags: serde_json::Value,
}

/// List all devices for the current tenant.
#[utoipa::path(
    get,
    path = "/api/v1/devices",
    tag = "devices",
    responses(
        (status = 200, description = "Tenant's devices", body = Vec<DeviceDto>),
        (status = 401, description = "Missing or invalid bearer token")
    ),
    security(("bearer" = []))
)]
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

/// Fetch one device by id.
#[utoipa::path(
    get,
    path = "/api/v1/devices/{id}",
    tag = "devices",
    params(("id" = Uuid, Path, description = "Device id")),
    responses(
        (status = 200, body = DeviceDto),
        (status = 404, description = "No device with that id in your tenant")
    ),
    security(("bearer" = []))
)]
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

/// Body of a command-issue request.
#[derive(Deserialize, ToSchema)]
pub struct IssueCommandReq {
    /// One of: `reboot`, `shutdown`, `restart_service`, `clear_tmp`,
    /// `update_agent`, `rotate_cert`, `run_script`, `collect_diagnostics`.
    pub kind: String,
    /// Kind-specific JSON payload. E.g. `{"service": "nginx"}` for
    /// `restart_service`. Defaults to `{}`.
    #[serde(default)]
    #[schema(value_type = Object)]
    pub payload: serde_json::Value,
    /// Soft timeout in seconds. Clamped to [1, 3600]. Default 60.
    #[serde(default = "default_timeout")]
    pub timeout_seconds: i64,
    /// Optional idempotency key — repeated requests with the same key
    /// per tenant won't duplicate the command.
    pub idempotency_key: Option<String>,
}

fn default_timeout() -> i64 {
    60
}

#[derive(Serialize, ToSchema)]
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

/// Queue a command for delivery to a device. Requires role `operator` or higher.
#[utoipa::path(
    post,
    path = "/api/v1/devices/{id}/commands",
    tag = "commands",
    params(("id" = Uuid, Path, description = "Device id")),
    request_body = IssueCommandReq,
    responses(
        (status = 200, body = IssueCommandResp),
        (status = 400, description = "Unknown command kind or out-of-range timeout"),
        (status = 403, description = "Caller is not operator/admin/owner"),
        (status = 404, description = "Device not in tenant")
    ),
    security(("bearer" = []))
)]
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

    // For update_agent the server fills the payload from its binary store
    // (sha256/size/signature), so the device can't be pointed at arbitrary
    // bytes; other kinds pass through unchanged.
    let payload = super::commands::resolve_payload(&state, &req.kind, &req.payload).await?;
    let payload_bytes = serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec());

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
    .bind(&payload)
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

// ── GET /devices/:id/commands ───────────────────────────────────────────────

#[derive(Serialize, ToSchema)]
pub struct CommandDto {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Captured stdout (terminal state only). May be `null` while the
    /// command is still pending/running, or if the agent produced no output.
    pub stdout: Option<String>,
    /// Captured stderr (terminal state only).
    pub stderr: Option<String>,
    /// Failure reason populated by the agent / server for `failed` commands.
    pub error_message: Option<String>,
}

/// Recent command history (most-recent first, capped at 100).
#[utoipa::path(
    get,
    path = "/api/v1/devices/{id}/commands",
    tag = "commands",
    params(("id" = Uuid, Path, description = "Device id")),
    responses((status = 200, body = Vec<CommandDto>)),
    security(("bearer" = []))
)]
pub async fn list_commands(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(device_id): Path<Uuid>,
) -> ApiResult<Json<Vec<CommandDto>>> {
    let rows = commands_repo::history_for_device(&state.db, ctx.tenant_id, device_id, 100).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| CommandDto {
                id: r.id,
                kind: r.kind,
                status: r.status,
                exit_code: r.exit_code,
                created_at: r.created_at,
                completed_at: r.completed_at,
                stdout: r.stdout,
                stderr: r.stderr,
                error_message: r.error_message,
            })
            .collect(),
    ))
}

// ── GET /devices/:id/metrics ────────────────────────────────────────────────

#[derive(Deserialize, IntoParams)]
pub struct MetricsQuery {
    /// Window in minutes; default 60, max 1440 (24h).
    #[serde(default = "default_window")]
    pub window_minutes: i64,
}
fn default_window() -> i64 {
    60
}

/// Series of recent samples. Parallel arrays indexed by `ts`.
#[derive(Serialize, ToSchema)]
pub struct MetricsResp {
    /// Unix timestamps in seconds.
    pub ts: Vec<i64>,
    pub cpu_pct: Vec<Option<f32>>,
    pub mem_pct: Vec<Option<f32>>,
    pub disk_pct: Vec<Option<f32>>,
    pub temp_cpu_c: Vec<Option<f32>>,
}

/// Time-series metrics for a device within the requested window.
#[utoipa::path(
    get,
    path = "/api/v1/devices/{id}/metrics",
    tag = "metrics",
    params(
        ("id" = Uuid, Path, description = "Device id"),
        MetricsQuery
    ),
    responses((status = 200, body = MetricsResp)),
    security(("bearer" = []))
)]
pub async fn list_metrics(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(device_id): Path<Uuid>,
    Query(q): Query<MetricsQuery>,
) -> ApiResult<Json<MetricsResp>> {
    // Ensure device belongs to tenant before returning data.
    let _ = devices::get(
        &state.db,
        TenantId::from_uuid(ctx.tenant_id),
        DeviceId::from_uuid(device_id),
    )
    .await?
    .ok_or(ApiError::NotFound)?;

    let window = q.window_minutes.clamp(1, 1440);
    let rows = metrics_repo::recent_for_device(&state.db, device_id, window).await?;

    let mut ts = Vec::with_capacity(rows.len());
    let mut cpu = Vec::with_capacity(rows.len());
    let mut mem = Vec::with_capacity(rows.len());
    let mut disk = Vec::with_capacity(rows.len());
    let mut temp = Vec::with_capacity(rows.len());

    for r in rows {
        ts.push(r.ts.timestamp());
        cpu.push(r.cpu_pct);
        mem.push(r.mem_pct);
        disk.push(r.disk_pct);
        temp.push(r.temp_cpu_c);
    }

    Ok(Json(MetricsResp {
        ts,
        cpu_pct: cpu,
        mem_pct: mem,
        disk_pct: disk,
        temp_cpu_c: temp,
    }))
}
