//! HTTP/WebSocket API. Mounted on `cfg.http_bind`.

mod error;
mod mw;
mod openapi;
mod routes;
mod ws;

use crate::AppState;
use axum::{middleware as axum_mw, Router};
use tower_http::{compression::CompressionLayer, cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub async fn serve(state: AppState) -> anyhow::Result<()> {
    // Routes that require authentication.
    let authed = Router::new()
        .nest("/devices", routes::devices::router())
        .nest("/commands", routes::commands::router())
        .nest("/alerts", routes::alerts::router())
        .nest("/alert-rules", routes::alert_rules::router())
        .nest("/agent-releases", routes::agent_releases::router())
        .nest("/audit", routes::audit::router())
        .nest("/scripts", routes::scripts::router())
        .nest("/security", routes::security::router())
        .nest("/tenants", routes::tenants::router())
        .nest("/users", routes::users::router())
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            mw::auth::require_auth,
        ));

    // Public routes (no auth).
    let public = Router::new().nest("/auth", routes::auth::router()).route(
        "/version",
        axum::routing::get(|| async { env!("CARGO_PKG_VERSION") }),
    );

    // Swagger UI at /docs, raw OpenAPI JSON at /api-doc/openapi.json.
    let docs = SwaggerUi::new("/docs").url("/api-doc/openapi.json", openapi::ApiDoc::openapi());

    let app = Router::new()
        .nest("/api/v1", public.merge(authed))
        .merge(docs)
        .route("/ws", axum::routing::get(ws::handler))
        .route("/healthz", axum::routing::get(routes::health::live))
        .route("/readyz", axum::routing::get(routes::health::ready))
        .route("/metrics", axum::routing::get(crate::metrics::handler))
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            crate::metrics::track_http,
        ))
        // Route-template-named server spans + inbound `traceparent` join. The
        // span maker is always installed; its OTel attributes are only exported
        // when an OTLP endpoint is configured (otherwise it's a plain span).
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(mw::trace::make_http_span)
                .on_response(
                    |res: &axum::http::Response<_>,
                     _latency: std::time::Duration,
                     span: &tracing::Span| {
                        span.record("http.response.status_code", res.status().as_u16());
                    },
                ),
        )
        .layer(CompressionLayer::new())
        // TODO: replace with an origin allowlist before production deployment.
        .layer(CorsLayer::permissive())
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(&state.cfg.http_bind).await?;
    tracing::info!(
        bind = %state.cfg.http_bind,
        docs = "/docs",
        spec = "/api-doc/openapi.json",
        "http listening"
    );
    // Stop accepting new connections on shutdown and let in-flight requests
    // finish. WebSocket handlers observe `state.shutdown` too, so long-lived
    // dashboard sockets close instead of blocking the drain.
    let shutdown = state.shutdown.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move { shutdown.cancelled().await })
        .await?;
    tracing::info!("http server stopped");
    Ok(())
}
