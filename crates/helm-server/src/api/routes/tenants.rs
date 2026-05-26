//! Tenant info. Today a user belongs to exactly one tenant (see
//! `helm.users.tenant_id`), so this is read-only — `/tenants/me` returns
//! the caller's tenant plus a device count.
//!
//! A real tenant switcher needs a many-to-many `user_tenants` join table
//! and a JWT re-issue flow; tracked on the roadmap.

use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::storage::tenants;
use crate::AppState;
use axum::{
    extract::{Extension, State},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(me))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct TenantDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub plan: String,
    pub max_devices: i32,
    pub device_count: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[utoipa::path(
    get, path = "/api/v1/tenants/me",
    responses((status = 200, body = TenantDto), (status = 404)),
    security(("bearer" = []))
)]
pub async fn me(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
) -> ApiResult<Json<TenantDto>> {
    let row = tenants::get(&state.db, ctx.tenant_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let device_count = tenants::device_count(&state.db, ctx.tenant_id).await?;
    Ok(Json(TenantDto {
        id: row.id,
        slug: row.slug,
        name: row.name,
        plan: row.plan,
        max_devices: row.max_devices,
        device_count,
        created_at: row.created_at,
    }))
}
