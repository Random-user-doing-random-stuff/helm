use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::storage::alert_rules;
use crate::AppState;
use axum::{
    extract::{Extension, Path, State},
    routing::{get, patch},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).put(update).delete(delete_one))
        .route("/{id}/enabled", patch(set_enabled))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AlertRuleDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: String,
    pub selector: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<alert_rules::AlertRuleRow> for AlertRuleDto {
    fn from(r: alert_rules::AlertRuleRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            enabled: r.enabled,
            metric: r.metric,
            operator: r.operator,
            threshold: r.threshold,
            window_seconds: r.window_seconds,
            severity: r.severity,
            selector: r.selector,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AlertRuleInput {
    pub name: String,
    pub description: Option<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    #[serde(default = "default_window")]
    pub window_seconds: i32,
    pub severity: String,
    #[serde(default)]
    pub selector: serde_json::Value,
}
fn default_enabled() -> bool {
    true
}
fn default_window() -> i32 {
    60
}

const ALLOWED_METRICS: &[&str] = &["cpu_pct", "mem_pct", "disk_pct", "temp_cpu_c"];
const ALLOWED_OPERATORS: &[&str] = &[">", ">=", "<", "<=", "=="];
const ALLOWED_SEVERITIES: &[&str] = &["info", "warn", "error", "critical"];

fn validate(input: &AlertRuleInput) -> ApiResult<()> {
    if input.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name is required".into()));
    }
    if !ALLOWED_METRICS.contains(&input.metric.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "metric must be one of {ALLOWED_METRICS:?}"
        )));
    }
    if !ALLOWED_OPERATORS.contains(&input.operator.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "operator must be one of {ALLOWED_OPERATORS:?}"
        )));
    }
    if !ALLOWED_SEVERITIES.contains(&input.severity.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "severity must be one of {ALLOWED_SEVERITIES:?}"
        )));
    }
    if input.window_seconds < 1 || input.window_seconds > 3600 {
        return Err(ApiError::BadRequest(
            "window_seconds must be between 1 and 3600".into(),
        ));
    }
    Ok(())
}

fn require_admin(ctx: &AuthCtx) -> ApiResult<()> {
    let role = Role::parse(&ctx.role).ok_or(ApiError::Forbidden)?;
    if !role.can_manage_users() {
        // can_manage_users currently means Admin or Owner — same gate we
        // want for rule mutation.
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

#[utoipa::path(
    get, path = "/api/v1/alert-rules",
    responses((status = 200, body = Vec<AlertRuleDto>)),
    security(("bearer" = []))
)]
pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<Vec<AlertRuleDto>>> {
    let rows = alert_rules::list(&state.db, ctx.tenant_id).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get, path = "/api/v1/alert-rules/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 200, body = AlertRuleDto), (status = 404)),
    security(("bearer" = []))
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AlertRuleDto>> {
    let row = alert_rules::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    post, path = "/api/v1/alert-rules",
    request_body = AlertRuleInput,
    responses((status = 201, body = AlertRuleDto), (status = 400), (status = 403)),
    security(("bearer" = []))
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(input): Json<AlertRuleInput>,
) -> ApiResult<Json<AlertRuleDto>> {
    require_admin(&ctx)?;
    validate(&input)?;

    let id = alert_rules::create(
        &state.db,
        alert_rules::NewAlertRule {
            tenant_id: ctx.tenant_id,
            created_by: ctx.user_id,
            name: input.name.trim(),
            description: input.description.as_deref(),
            enabled: input.enabled,
            metric: &input.metric,
            operator: &input.operator,
            threshold: input.threshold,
            window_seconds: input.window_seconds,
            severity: &input.severity,
            selector: input.selector,
        },
    )
    .await?;

    let row = alert_rules::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::Internal(anyhow::anyhow!(
            "row just inserted disappeared"
        )))?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    put, path = "/api/v1/alert-rules/{id}",
    params(("id" = Uuid, Path,)),
    request_body = AlertRuleInput,
    responses((status = 200, body = AlertRuleDto), (status = 404), (status = 403)),
    security(("bearer" = []))
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
    Json(input): Json<AlertRuleInput>,
) -> ApiResult<Json<AlertRuleDto>> {
    require_admin(&ctx)?;
    validate(&input)?;

    let ok = alert_rules::update(
        &state.db,
        alert_rules::UpdateAlertRule {
            tenant_id: ctx.tenant_id,
            id,
            name: input.name.trim(),
            description: input.description.as_deref(),
            enabled: input.enabled,
            metric: &input.metric,
            operator: &input.operator,
            threshold: input.threshold,
            window_seconds: input.window_seconds,
            severity: &input.severity,
            selector: input.selector,
        },
    )
    .await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    let row = alert_rules::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    delete, path = "/api/v1/alert-rules/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 204), (status = 404), (status = 403)),
    security(("bearer" = []))
)]
pub async fn delete_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<axum::http::StatusCode> {
    require_admin(&ctx)?;
    let ok = alert_rules::delete(&state.db, ctx.tenant_id, id).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EnabledPatch {
    pub enabled: bool,
}

#[utoipa::path(
    patch, path = "/api/v1/alert-rules/{id}/enabled",
    params(("id" = Uuid, Path,)),
    request_body = EnabledPatch,
    responses((status = 204), (status = 404), (status = 403)),
    security(("bearer" = []))
)]
pub async fn set_enabled(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
    Json(patch): Json<EnabledPatch>,
) -> ApiResult<axum::http::StatusCode> {
    require_admin(&ctx)?;
    let ok = alert_rules::set_enabled(&state.db, ctx.tenant_id, id, patch.enabled).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}
