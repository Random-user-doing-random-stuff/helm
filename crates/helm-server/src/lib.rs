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
pub mod storage;

use std::sync::Arc;

/// State shared by every request handler. Mirrors what `main.rs` builds.
#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<config::Config>,
    pub db: sqlx::PgPool,
    pub bus: Arc<bus::Bus>,
    pub ca: Arc<crypto::ca::Ca>,
    pub signer: Arc<crypto::signing::CommandSigner>,
}
