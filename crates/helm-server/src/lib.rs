//! Library face of helm-server, used by integration tests.
//!
//! The `main.rs` binary keeps the same module layout; this `lib.rs` simply
//! re-declares the public modules so `tests/` can reach them without going
//! through the binary entry point.

pub mod alerts;
pub mod api;
pub mod auth;
pub mod bus;
pub mod config;
pub mod crypto;
pub mod ingestion;
pub mod liveness;
pub mod metrics;
pub mod storage;

use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// State shared by every request handler. Mirrors what `main.rs` builds.
#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<config::Config>,
    pub db: sqlx::PgPool,
    pub bus: Arc<bus::Bus>,
    pub ca: Arc<crypto::ca::Ca>,
    pub signer: Arc<crypto::signing::CommandSigner>,
    /// Cancelled on SIGTERM/SIGINT to drive graceful shutdown across the HTTP
    /// server, gRPC server, alert engine, and the live device/WS streams.
    pub shutdown: CancellationToken,
    /// Per-device token-bucket limiter guarding the gRPC ingestion RPCs.
    pub ratelimit: Arc<ingestion::ratelimit::RateLimiter>,
    /// Process-lifetime counters exported at `GET /metrics`.
    pub metrics: Arc<metrics::Metrics>,
}

impl AppState {
    /// Assemble shared state, deriving the shutdown token and the ingestion
    /// rate limiter from config. Both `main.rs` and the integration tests go
    /// through here so the derived fields live in exactly one place.
    pub fn new(
        cfg: Arc<config::Config>,
        db: sqlx::PgPool,
        bus: Arc<bus::Bus>,
        ca: Arc<crypto::ca::Ca>,
        signer: Arc<crypto::signing::CommandSigner>,
    ) -> Self {
        let ratelimit = Arc::new(ingestion::ratelimit::RateLimiter::new(
            cfg.grpc_rate_limit_burst,
            cfg.grpc_rate_limit_per_sec,
        ));
        Self {
            cfg,
            db,
            bus,
            ca,
            signer,
            shutdown: CancellationToken::new(),
            ratelimit,
            metrics: Arc::new(metrics::Metrics::default()),
        }
    }
}
