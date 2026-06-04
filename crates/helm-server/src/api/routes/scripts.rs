//! Pre-approved scripts. Used by the `run_script` command — the agent
//! validates the script_hash against `/etc/fleet/scripts/` (compile-time
//! allow-list, never extended at runtime), so the dashboard is just an
//! ergonomic editor + history of what's been approved.

use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::storage::scripts;
use crate::AppState;
use axum::{
    extract::{Extension, Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).put(update).delete(archive))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ScriptDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    /// Hex-encoded SHA-256 of `content`. Pin this in `run_script` payloads
    /// to detect tampering between issue and execution.
    pub content_hash: String,
    pub content: String,
    pub interpreter: String,
    pub timeout_seconds: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<scripts::ScriptRow> for ScriptDto {
    fn from(r: scripts::ScriptRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            content_hash: hex::encode(r.content_hash),
            content: r.content,
            interpreter: r.interpreter,
            timeout_seconds: r.timeout_seconds,
            created_at: r.created_at,
            archived_at: r.archived_at,
        }
    }
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ScriptInput {
    pub name: String,
    pub description: Option<String>,
    pub content: String,
    #[serde(default = "default_interpreter")]
    pub interpreter: String,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: i32,
}
fn default_interpreter() -> String {
    "/bin/sh".into()
}
fn default_timeout() -> i32 {
    60
}

const ALLOWED_INTERPRETERS: &[&str] = &["/bin/sh", "/bin/bash", "/usr/bin/python3"];

fn validate(input: &ScriptInput) -> ApiResult<()> {
    if input.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name is required".into()));
    }
    if input.content.trim().is_empty() {
        return Err(ApiError::BadRequest("content is required".into()));
    }
    if input.content.len() > 64 * 1024 {
        return Err(ApiError::BadRequest("content exceeds 64 KiB".into()));
    }
    if !ALLOWED_INTERPRETERS.contains(&input.interpreter.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "interpreter must be one of {ALLOWED_INTERPRETERS:?}"
        )));
    }
    if input.timeout_seconds < 1 || input.timeout_seconds > 3600 {
        return Err(ApiError::BadRequest(
            "timeout_seconds must be between 1 and 3600".into(),
        ));
    }
    Ok(())
}

fn require_admin(ctx: &AuthCtx) -> ApiResult<()> {
    let role = Role::parse(&ctx.role).ok_or(ApiError::Forbidden)?;
    if !role.can_manage_config() {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct ListQuery {
    /// Include archived scripts (default `false`).
    #[serde(default)]
    pub include_archived: bool,
}

#[utoipa::path(
    get, path = "/api/v1/scripts",
    params(ListQuery),
    responses((status = 200, body = Vec<ScriptDto>)),
    security(("bearer" = []))
)]
pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<ScriptDto>>> {
    let rows = scripts::list(&state.db, ctx.tenant_id, q.include_archived).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get, path = "/api/v1/scripts/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 200, body = ScriptDto), (status = 404)),
    security(("bearer" = []))
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ScriptDto>> {
    let row = scripts::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    post, path = "/api/v1/scripts",
    request_body = ScriptInput,
    responses((status = 201, body = ScriptDto), (status = 400), (status = 403)),
    security(("bearer" = []))
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(input): Json<ScriptInput>,
) -> ApiResult<Json<ScriptDto>> {
    require_admin(&ctx)?;
    validate(&input)?;
    let id = scripts::create(
        &state.db,
        scripts::NewScript {
            tenant_id: ctx.tenant_id,
            created_by: ctx.user_id,
            name: input.name.trim(),
            description: input.description.as_deref(),
            content: &input.content,
            interpreter: &input.interpreter,
            timeout_seconds: input.timeout_seconds,
        },
    )
    .await?;
    let row = scripts::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::Internal(anyhow::anyhow!(
            "row just inserted disappeared"
        )))?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    put, path = "/api/v1/scripts/{id}",
    params(("id" = Uuid, Path,)),
    request_body = ScriptInput,
    responses((status = 200, body = ScriptDto), (status = 404), (status = 403)),
    security(("bearer" = []))
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
    Json(input): Json<ScriptInput>,
) -> ApiResult<Json<ScriptDto>> {
    require_admin(&ctx)?;
    validate(&input)?;
    let ok = scripts::update(
        &state.db,
        scripts::UpdateScript {
            tenant_id: ctx.tenant_id,
            id,
            name: input.name.trim(),
            description: input.description.as_deref(),
            content: &input.content,
            interpreter: &input.interpreter,
            timeout_seconds: input.timeout_seconds,
        },
    )
    .await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    let row = scripts::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    delete, path = "/api/v1/scripts/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 204), (status = 404), (status = 403)),
    security(("bearer" = []))
)]
pub async fn archive(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<axum::http::StatusCode> {
    require_admin(&ctx)?;
    let ok = scripts::archive(&state.db, ctx.tenant_id, id).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}
