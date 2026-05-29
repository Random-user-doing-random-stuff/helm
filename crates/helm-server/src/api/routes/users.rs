//! User management within a tenant. Admin/Owner only.
//!
//! Guards beyond the RBAC check:
//!   - You cannot deactivate yourself (would lock the org out)
//!   - You cannot demote the last remaining admin/owner
//!   - You cannot change your own role (admin escalation prevention)
//!
//! Everything mutating writes an audit_log entry.

use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::rbac::Role;
use crate::storage::users;
use crate::AppState;
use axum::{
    extract::{Extension, Path, State},
    routing::{get, patch, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list).post(invite))
        // `/me` MUST be registered before `/{id}` so axum doesn't treat
        // the literal "me" as a UUID path param. The handler is
        // accessible to every authenticated role (viewer included) —
        // it's just the calling user's own row.
        .route("/me", get(me))
        .route("/{id}", get(get_one).delete(deactivate))
        .route("/{id}/role", patch(set_role))
        .route("/{id}/reactivate", post(reactivate))
        .route("/{id}/password", post(reset_password))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct UserDto {
    pub id: Uuid,
    pub email: String,
    pub full_name: Option<String>,
    pub role: String,
    pub totp_enabled: bool,
    pub last_login_at: Option<chrono::DateTime<chrono::Utc>>,
    pub failed_logins: i32,
    pub locked_until: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub deactivated_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<users::UserRow> for UserDto {
    fn from(r: users::UserRow) -> Self {
        Self {
            id: r.id,
            email: r.email,
            full_name: r.full_name,
            role: r.role,
            totp_enabled: r.totp_enabled,
            last_login_at: r.last_login_at,
            failed_logins: r.failed_logins,
            locked_until: r.locked_until,
            created_at: r.created_at,
            deactivated_at: r.deleted_at,
        }
    }
}

const ALLOWED_ROLES: &[&str] = &["viewer", "operator", "admin", "owner"];

fn require_admin(ctx: &AuthCtx) -> ApiResult<()> {
    let role = Role::parse(&ctx.role).ok_or(ApiError::Forbidden)?;
    if !role.can_manage_users() {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

fn validate_role(role: &str) -> ApiResult<()> {
    if !ALLOWED_ROLES.contains(&role) {
        return Err(ApiError::BadRequest(format!(
            "role must be one of {ALLOWED_ROLES:?}"
        )));
    }
    Ok(())
}

#[utoipa::path(
    get, path = "/api/v1/users",
    responses((status = 200, body = Vec<UserDto>)),
    security(("bearer" = []))
)]
pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<Vec<UserDto>>> {
    require_admin(&ctx)?;
    let rows = users::list(&state.db, ctx.tenant_id).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// The caller's own row. No admin gate — every authenticated user can
/// see their own profile. Used by the dashboard to render the operator
/// line + MFA status on the settings page without dragging the full
/// user list down (which was admin-only and noisy in the logs).
#[utoipa::path(
    get, path = "/api/v1/users/me",
    responses((status = 200, body = UserDto), (status = 404)),
    security(("bearer" = []))
)]
pub async fn me(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<UserDto>> {
    let row = users::get(&state.db, ctx.tenant_id, ctx.user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    get, path = "/api/v1/users/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 200, body = UserDto), (status = 404)),
    security(("bearer" = []))
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<UserDto>> {
    require_admin(&ctx)?;
    let row = users::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct InviteReq {
    pub email: String,
    pub full_name: Option<String>,
    pub role: String,
    /// Initial password. The recipient should change it on first login.
    /// (Real email-based invite flow is a 1.0 follow-up.)
    pub password: String,
}

#[utoipa::path(
    post, path = "/api/v1/users",
    request_body = InviteReq,
    responses((status = 201, body = UserDto), (status = 400), (status = 403), (status = 409)),
    security(("bearer" = []))
)]
pub async fn invite(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(req): Json<InviteReq>,
) -> ApiResult<Json<UserDto>> {
    require_admin(&ctx)?;
    if req.email.trim().is_empty() || !req.email.contains('@') {
        return Err(ApiError::BadRequest("valid email is required".into()));
    }
    if req.password.len() < 8 {
        return Err(ApiError::BadRequest(
            "password must be at least 8 chars".into(),
        ));
    }
    validate_role(&req.role)?;

    let id = users::create(
        &state.db,
        users::NewUser {
            tenant_id: ctx.tenant_id,
            email: req.email.trim(),
            full_name: req.full_name.as_deref().map(str::trim),
            role: &req.role,
            password: &req.password,
        },
    )
    .await
    .map_err(|e| {
        // Map uniqueness violation (email already exists in tenant) to 409.
        if let Some(db_err) = e
            .downcast_ref::<sqlx::Error>()
            .and_then(|s| s.as_database_error())
        {
            if db_err.is_unique_violation() {
                return ApiError::Conflict("a user with that email already exists".into());
            }
        }
        ApiError::Internal(e)
    })?;

    let row = users::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::Internal(anyhow::anyhow!(
            "invited user disappeared"
        )))?;
    Ok(Json(row.into()))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct RolePatch {
    pub role: String,
}

#[utoipa::path(
    patch, path = "/api/v1/users/{id}/role",
    params(("id" = Uuid, Path,)),
    request_body = RolePatch,
    responses((status = 200, body = UserDto), (status = 400), (status = 403), (status = 404), (status = 409)),
    security(("bearer" = []))
)]
pub async fn set_role(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
    Json(req): Json<RolePatch>,
) -> ApiResult<Json<UserDto>> {
    require_admin(&ctx)?;
    validate_role(&req.role)?;
    if id == ctx.user_id {
        return Err(ApiError::BadRequest("cannot change your own role".into()));
    }

    // Don't let the last admin be demoted.
    if matches!(req.role.as_str(), "viewer" | "operator") {
        let target = users::get(&state.db, ctx.tenant_id, id)
            .await?
            .ok_or(ApiError::NotFound)?;
        let is_currently_admin = matches!(target.role.as_str(), "admin" | "owner");
        if is_currently_admin {
            let admin_count = users::count_admins(&state.db, ctx.tenant_id).await?;
            if admin_count <= 1 {
                return Err(ApiError::Conflict(
                    "cannot demote the last admin/owner in this tenant".into(),
                ));
            }
        }
    }

    let ok = users::set_role(&state.db, ctx.tenant_id, id, &req.role).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    let row = users::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[utoipa::path(
    delete, path = "/api/v1/users/{id}",
    params(("id" = Uuid, Path,)),
    responses((status = 204), (status = 400), (status = 403), (status = 404), (status = 409)),
    security(("bearer" = []))
)]
pub async fn deactivate(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<axum::http::StatusCode> {
    require_admin(&ctx)?;
    if id == ctx.user_id {
        return Err(ApiError::BadRequest("cannot deactivate yourself".into()));
    }
    let target = users::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if matches!(target.role.as_str(), "admin" | "owner") {
        let admin_count = users::count_admins(&state.db, ctx.tenant_id).await?;
        if admin_count <= 1 {
            return Err(ApiError::Conflict(
                "cannot deactivate the last admin/owner in this tenant".into(),
            ));
        }
    }
    let ok = users::deactivate(&state.db, ctx.tenant_id, id).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post, path = "/api/v1/users/{id}/reactivate",
    params(("id" = Uuid, Path,)),
    responses((status = 200, body = UserDto), (status = 403), (status = 404)),
    security(("bearer" = []))
)]
pub async fn reactivate(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<UserDto>> {
    require_admin(&ctx)?;
    let ok = users::reactivate(&state.db, ctx.tenant_id, id).await?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    let row = users::get(&state.db, ctx.tenant_id, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(row.into()))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PasswordResetReq {
    pub password: String,
}

#[utoipa::path(
    post, path = "/api/v1/users/{id}/password",
    params(("id" = Uuid, Path,)),
    request_body = PasswordResetReq,
    responses((status = 204), (status = 400), (status = 403), (status = 404)),
    security(("bearer" = []))
)]
pub async fn reset_password(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
    Json(req): Json<PasswordResetReq>,
) -> ApiResult<axum::http::StatusCode> {
    require_admin(&ctx)?;
    if req.password.len() < 8 {
        return Err(ApiError::BadRequest(
            "password must be at least 8 chars".into(),
        ));
    }
    let ok = users::reset_password(&state.db, ctx.tenant_id, id, &req.password)
        .await
        .map_err(ApiError::Internal)?;
    if !ok {
        return Err(ApiError::NotFound);
    }
    Ok(axum::http::StatusCode::NO_CONTENT)
}
