use crate::api::error::ApiResult;
use crate::api::mw::auth::AuthCtx;
use crate::storage::audit;
use crate::AppState;
use axum::{
    extract::{Extension, Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list))
}

#[derive(Deserialize, IntoParams)]
pub struct ListQuery {
    /// Number of rows to return. Clamped to [1, 500]. Default 100.
    #[serde(default = "default_limit")]
    pub limit: i64,
}
fn default_limit() -> i64 {
    100
}

#[derive(Serialize, ToSchema)]
pub struct AuditDto {
    pub id: i64,
    /// User who performed the action, or null if it was the system.
    pub actor_user_id: Option<Uuid>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<Uuid>,
    #[schema(value_type = Object)]
    pub payload: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Recent audit entries (append-only, hash-chained).
#[utoipa::path(
    get,
    path = "/api/v1/audit",
    tag = "audit",
    params(ListQuery),
    responses((status = 200, body = Vec<AuditDto>)),
    security(("bearer" = []))
)]
pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<AuditDto>>> {
    let rows = audit::list_recent(&state.db, ctx.tenant_id, q.limit.clamp(1, 500)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| AuditDto {
                id: r.id,
                actor_user_id: r.actor_user_id,
                action: r.action,
                target_type: r.target_type,
                target_id: r.target_id,
                payload: r.payload,
                created_at: r.created_at,
            })
            .collect(),
    ))
}
