//! Per-user security settings: TOTP enrollment + status.
//!
//! Flow:
//!   1. GET  /security/totp/status  → tells the UI whether the current user
//!      has TOTP enabled.
//!   2. POST /security/totp/setup   → mints a fresh secret, stashes it in
//!      `helm.users.totp_secret`, returns the otpauth URL + a base64 PNG QR.
//!      `totp_enabled` stays false until the user proves they scanned it.
//!   3. POST /security/totp/enable  → user submits a code; if it verifies
//!      against the staged secret, flip `totp_enabled = true`.
//!   4. POST /security/totp/disable → require current password + code, then
//!      zero out the secret and flip the flag back.

use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::auth::{password, totp};
use crate::AppState;
use axum::{
    extract::{Extension, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/totp/status", get(totp_status))
        .route("/totp/setup", post(totp_setup))
        .route("/totp/enable", post(totp_enable))
        .route("/totp/disable", post(totp_disable))
}

#[derive(Serialize, ToSchema)]
pub struct TotpStatus {
    pub enabled: bool,
    /// True if there's a staged (not-yet-enabled) secret waiting to be verified.
    pub pending: bool,
}

#[derive(sqlx::FromRow)]
struct UserSecRow {
    totp_enabled: bool,
    totp_secret: Option<Vec<u8>>,
    password_hash: String,
    email: String,
}

async fn load_user(state: &AppState, user_id: uuid::Uuid) -> ApiResult<UserSecRow> {
    sqlx::query_as::<_, UserSecRow>(
        r#"SELECT totp_enabled, totp_secret, password_hash, email
             FROM helm.users
            WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)
}

#[utoipa::path(
    get, path = "/api/v1/security/totp/status",
    responses((status = 200, body = TotpStatus)),
    security(("bearer" = []))
)]
pub async fn totp_status(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<TotpStatus>> {
    let user = load_user(&state, ctx.user_id).await?;
    Ok(Json(TotpStatus {
        enabled: user.totp_enabled,
        pending: !user.totp_enabled && user.totp_secret.is_some(),
    }))
}

#[derive(Serialize, ToSchema)]
pub struct TotpSetupResp {
    /// otpauth:// URL — paste into a password manager.
    pub provisioning_url: String,
    /// PNG, base64-encoded, ready for an `<img src="data:image/png;base64,…">`.
    pub qr_png_base64: String,
}

#[utoipa::path(
    post, path = "/api/v1/security/totp/setup",
    responses((status = 200, body = TotpSetupResp), (status = 409, description = "TOTP already enabled")),
    security(("bearer" = []))
)]
pub async fn totp_setup(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<TotpSetupResp>> {
    let user = load_user(&state, ctx.user_id).await?;
    if user.totp_enabled {
        return Err(ApiError::Conflict(
            "TOTP already enabled; disable first".into(),
        ));
    }

    let secret = totp::generate_secret().map_err(ApiError::Internal)?;
    sqlx::query("UPDATE helm.users SET totp_secret = $1 WHERE id = $2")
        .bind(&secret[..])
        .bind(ctx.user_id)
        .execute(&state.db)
        .await?;

    let url = totp::provisioning_url(&secret, &user.email).map_err(ApiError::Internal)?;
    let qr = totp::qr_base64_png(&secret, &user.email).map_err(ApiError::Internal)?;

    Ok(Json(TotpSetupResp {
        provisioning_url: url,
        qr_png_base64: qr,
    }))
}

#[derive(Deserialize, ToSchema)]
pub struct TotpEnableReq {
    /// The 6-digit code the user's authenticator app shows right now.
    pub code: String,
}

#[utoipa::path(
    post, path = "/api/v1/security/totp/enable",
    request_body = TotpEnableReq,
    responses(
        (status = 204),
        (status = 400, description = "No staged secret (call /setup first)"),
        (status = 401, description = "Code doesn't match")
    ),
    security(("bearer" = []))
)]
pub async fn totp_enable(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(req): Json<TotpEnableReq>,
) -> ApiResult<axum::http::StatusCode> {
    let user = load_user(&state, ctx.user_id).await?;
    if user.totp_enabled {
        return Ok(axum::http::StatusCode::NO_CONTENT);
    }
    let secret = user
        .totp_secret
        .ok_or_else(|| ApiError::BadRequest("Call /setup first".into()))?;
    if !totp::verify(&secret, &req.code) {
        return Err(ApiError::Unauthorized);
    }
    sqlx::query("UPDATE helm.users SET totp_enabled = true WHERE id = $1")
        .bind(ctx.user_id)
        .execute(&state.db)
        .await?;

    sqlx::query(
        r#"INSERT INTO helm.audit_log
             (tenant_id, actor_user_id, action, target_type, target_id, payload)
           VALUES ($1, $2, 'user_updated', 'user', $2, $3)"#,
    )
    .bind(ctx.tenant_id)
    .bind(ctx.user_id)
    .bind(serde_json::json!({ "totp_enabled": true }))
    .execute(&state.db)
    .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub struct TotpDisableReq {
    /// Current password — required to disable TOTP. Belt-and-braces.
    pub password: String,
    /// A current TOTP code as the second factor.
    pub code: String,
}

#[utoipa::path(
    post, path = "/api/v1/security/totp/disable",
    request_body = TotpDisableReq,
    responses((status = 204), (status = 401)),
    security(("bearer" = []))
)]
pub async fn totp_disable(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Json(req): Json<TotpDisableReq>,
) -> ApiResult<axum::http::StatusCode> {
    let user = load_user(&state, ctx.user_id).await?;
    if !password::verify(&req.password, &user.password_hash) {
        return Err(ApiError::Unauthorized);
    }
    let secret = user.totp_secret.ok_or(ApiError::Unauthorized)?;
    if !totp::verify(&secret, &req.code) {
        return Err(ApiError::Unauthorized);
    }
    sqlx::query("UPDATE helm.users SET totp_enabled = false, totp_secret = NULL WHERE id = $1")
        .bind(ctx.user_id)
        .execute(&state.db)
        .await?;

    sqlx::query(
        r#"INSERT INTO helm.audit_log
             (tenant_id, actor_user_id, action, target_type, target_id, payload)
           VALUES ($1, $2, 'user_updated', 'user', $2, $3)"#,
    )
    .bind(ctx.tenant_id)
    .bind(ctx.user_id)
    .bind(serde_json::json!({ "totp_enabled": false }))
    .execute(&state.db)
    .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
