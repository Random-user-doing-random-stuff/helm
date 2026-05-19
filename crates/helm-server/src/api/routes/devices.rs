use crate::api::error::{ApiError, ApiResult};
use crate::api::mw::auth::AuthCtx;
use crate::storage::devices;
use crate::AppState;
use axum::{
    extract::{Extension, Path, State},
    routing::get,
    Json, Router,
};
use helm_core::{DeviceId, TenantId};
use serde::Serialize;
use uuid::Uuid;

// Auth middleware is applied at the parent router (see api/mod.rs).
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list))
        .route("/:id", get(get_one))
}

#[derive(Serialize)]
pub struct DeviceDto {
    pub id: Uuid,
    pub hostname: String,
    pub status: String,
    pub last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    pub agent_version: Option<String>,
    pub tags: serde_json::Value,
}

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

pub async fn get_one(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DeviceDto>> {
    let row = devices::get(&state.db, TenantId::from_uuid(ctx.tenant_id), DeviceId::from_uuid(id))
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
