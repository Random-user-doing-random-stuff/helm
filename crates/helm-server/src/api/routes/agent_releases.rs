//! Read-only listing of published agent binaries (ADR-0005), so the dashboard
//! can offer an "Update agent" version picker. Binaries are server-global (not
//! tenant-scoped); the signature isn't exposed — the UI only needs identity.

use crate::api::error::ApiResult;
use crate::storage::agent_binaries;
use crate::AppState;
use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list))
}

#[derive(Serialize, ToSchema)]
pub struct AgentReleaseDto {
    pub version: String,
    /// Rust target triple, e.g. `aarch64-unknown-linux-gnu`.
    pub arch: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Published agent binaries, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/agent-releases",
    tag = "agent-releases",
    responses((status = 200, body = Vec<AgentReleaseDto>)),
    security(("bearer" = []))
)]
pub async fn list(State(state): State<AppState>) -> ApiResult<Json<Vec<AgentReleaseDto>>> {
    let rows = agent_binaries::list(&state.db).await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| AgentReleaseDto {
                version: r.version,
                arch: r.arch,
                sha256: r.sha256,
                size_bytes: r.size_bytes,
                created_at: r.created_at,
            })
            .collect(),
    ))
}
