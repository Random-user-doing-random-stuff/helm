use crate::api::error::{ApiError, ApiResult};
use crate::auth::{jwt, password, totp};
use crate::AppState;
use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new().route("/login", post(login))
}

#[derive(Deserialize, ToSchema)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
    /// Required when the user has TOTP enabled. 6-digit numeric.
    pub totp_code: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct LoginResp {
    /// Bearer this in `Authorization: Bearer <token>` on subsequent requests.
    pub access_token: String,
    /// Seconds until the token expires.
    pub expires_in: i64,
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    password_hash: String,
    role: String,
    totp_enabled: bool,
    totp_secret: Option<Vec<u8>>,
}

/// Exchange email + password (+ optional TOTP) for a short-lived JWT.
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body = LoginReq,
    responses(
        (status = 200, body = LoginResp),
        (status = 400, description = "TOTP code required but missing"),
        (status = 401, description = "Unknown user or wrong password")
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> ApiResult<Json<LoginResp>> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"SELECT id, tenant_id, password_hash, role::text AS role,
                  totp_enabled, totp_secret
             FROM helm.users
            WHERE email = $1 AND deleted_at IS NULL"#,
    )
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::Unauthorized)?;

    if !password::verify(&req.password, &user.password_hash) {
        return Err(ApiError::Unauthorized);
    }

    if user.totp_enabled {
        let code = req
            .totp_code
            .as_deref()
            .ok_or_else(|| ApiError::BadRequest("totp_code required".into()))?;
        let secret = user.totp_secret.as_deref().ok_or_else(|| {
            ApiError::Internal(anyhow::anyhow!(
                "user has totp_enabled but no secret stored"
            ))
        })?;
        if !totp::verify(secret, code) {
            return Err(ApiError::Unauthorized);
        }
    }

    let ttl = 3600;
    let token = jwt::issue(
        &state.cfg.jwt_secret,
        user.id,
        user.tenant_id,
        &user.role,
        ttl,
    )
    .map_err(ApiError::Internal)?;

    Ok(Json(LoginResp {
        access_token: token,
        expires_in: ttl,
    }))
}
