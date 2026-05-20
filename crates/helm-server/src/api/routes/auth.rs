use crate::api::error::{ApiError, ApiResult};
use crate::auth::{jwt, password};
use crate::AppState;
use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};

pub fn router() -> Router<AppState> {
    Router::new().route("/login", post(login))
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
    pub totp_code: Option<String>,
}

#[derive(Serialize)]
pub struct LoginResp {
    pub access_token: String,
    pub expires_in: i64,
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    password_hash: String,
    role: String,
    totp_enabled: bool,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> ApiResult<Json<LoginResp>> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"SELECT id, tenant_id, password_hash, role::text AS role, totp_enabled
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

    if user.totp_enabled && req.totp_code.is_none() {
        return Err(ApiError::BadRequest("totp_code required".into()));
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
