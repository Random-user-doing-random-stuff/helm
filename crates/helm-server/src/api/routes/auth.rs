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

/// After this many consecutive failures the account is locked for `LOCK_DURATION`.
const MAX_FAILED_LOGINS: i32 = 5;
const LOCK_DURATION: chrono::Duration = chrono::Duration::minutes(15);

#[derive(sqlx::FromRow)]
struct UserRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    password_hash: String,
    role: String,
    totp_enabled: bool,
    totp_secret: Option<Vec<u8>>,
    // `failed_logins` isn't read in Rust — the counter is incremented SQL-side
    // in `record_failed_login` — so it's intentionally not selected here.
    locked_until: Option<chrono::DateTime<chrono::Utc>>,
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
// `skip_all` so the password / TOTP code in `req` are never recorded; only the
// login identity (email, not a secret) is attached to the span.
#[tracing::instrument(name = "auth.login", skip_all, fields(auth.email = %req.email))]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> ApiResult<Json<LoginResp>> {
    let user = sqlx::query_as::<_, UserRow>(
        r#"SELECT id, tenant_id, password_hash, role::text AS role,
                  totp_enabled, totp_secret, locked_until
             FROM helm.users
            WHERE email = $1 AND deleted_at IS NULL"#,
    )
    .bind(&req.email)
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::Unauthorized)?;

    // Enforce account lockout.
    if let Some(until) = user.locked_until {
        if until > chrono::Utc::now() {
            return Err(ApiError::Unauthorized);
        }
    }

    if !password::verify(&req.password, &user.password_hash) {
        record_failed_login(&state.db, user.id).await;
        return Err(ApiError::Unauthorized);
    }

    // TOTP: a *wrong* code is a failed attempt too (it counts toward lockout),
    // so a leaked password can't be used to brute-force the 6-digit code space.
    // A *missing* code is a client error, not an attempt.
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
            record_failed_login(&state.db, user.id).await;
            return Err(ApiError::Unauthorized);
        }
    }

    // Fully authenticated — only now reset the failure counter and stamp the
    // login. Doing this *after* TOTP means a failed-TOTP attempt can't reset the
    // lockout or bump `last_login_at` (which would mask a brute-force pattern in
    // the audit/users view).
    let _ = sqlx::query(
        r#"UPDATE helm.users
              SET failed_logins = 0, locked_until = NULL, last_login_at = now()
            WHERE id = $1"#,
    )
    .bind(user.id)
    .execute(&state.db)
    .await;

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

/// Atomically record a failed login attempt and lock the account once it
/// reaches `MAX_FAILED_LOGINS`. One SQL statement so concurrent failures can't
/// race the counter — a read-modify-write would let N parallel attempts all
/// read `K` and all write `K+1`, so the threshold is never tripped. An
/// already-expired lock is forgiven here: the attempt counts as `1` (not
/// `threshold+1`), so a user isn't instantly re-locked on their first mistake
/// after a lockout lifts. (The caller has already rejected requests whose lock
/// is still in the future, so here `locked_until` is null or in the past.)
async fn record_failed_login(db: &sqlx::PgPool, user_id: uuid::Uuid) {
    // Delegates to the storage layer (where the atomic SQL is unit/integration
    // tested). Errors are swallowed — a failed counter write must not turn a
    // rejected login into a 500, and the lock is best-effort hardening.
    let _ = crate::storage::users::record_failed_login(
        db,
        user_id,
        MAX_FAILED_LOGINS,
        LOCK_DURATION.num_seconds() as f64,
    )
    .await;
}
