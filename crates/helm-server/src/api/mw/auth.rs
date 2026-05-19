use crate::api::error::ApiError;
use crate::auth::jwt;
use crate::AppState;
use axum::{
    extract::State,
    http::{header, Request},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

/// Authenticated principal injected by the middleware.
#[derive(Clone, Debug)]
pub struct AuthCtx {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub role: String,
}

pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, ApiError> {
    let header_val = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Unauthorized)?;

    let token = header_val
        .strip_prefix("Bearer ")
        .ok_or(ApiError::Unauthorized)?;

    let claims = jwt::verify(&state.cfg.jwt_secret, token).map_err(|_| ApiError::Unauthorized)?;

    req.extensions_mut().insert(AuthCtx {
        user_id: claims.sub,
        tenant_id: claims.tid,
        role: claims.role,
    });

    Ok(next.run(req).await)
}
