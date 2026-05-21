use crate::api::error::ApiResult;
use crate::api::mw::auth::AuthCtx;
use crate::storage::alerts;
use crate::AppState;
use axum::{
    extract::{Extension, Query, State},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list))
}

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}
fn default_limit() -> i64 {
    100
}

#[derive(Serialize)]
pub struct AlertDto {
    pub id: Uuid,
    pub device_id: Uuid,
    pub severity: String,
    pub state: String,
    pub title: String,
    pub trigger_value: Option<f64>,
    pub fired_at: chrono::DateTime<chrono::Utc>,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthCtx>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<AlertDto>>> {
    let rows = alerts::list_recent(&state.db, ctx.tenant_id, q.limit.clamp(1, 500)).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| AlertDto {
                id: r.id,
                device_id: r.device_id,
                severity: r.severity,
                state: r.state,
                title: r.title,
                trigger_value: r.trigger_value,
                fired_at: r.fired_at,
                resolved_at: r.resolved_at,
            })
            .collect(),
    ))
}
