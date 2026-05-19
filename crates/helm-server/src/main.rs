use helm_core::telemetry;
use std::sync::Arc;

mod api;
mod auth;
mod bus;
mod config;
mod crypto;
mod domain;
mod ingestion;
mod storage;

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<config::Config>,
    pub db: sqlx::PgPool,
    pub bus: Arc<bus::Bus>,
    pub ca: Arc<crypto::ca::Ca>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    telemetry::init("helm-server");

    let cfg = Arc::new(config::Config::load()?);

    tracing::info!(
        http = %cfg.http_bind,
        grpc = %cfg.grpc_bind,
        insecure = cfg.insecure,
        "starting helm-server"
    );

    let db = storage::connect(&cfg.database_url).await?;

    // Auto-bootstrap dev tenant + admin if database is empty.
    storage::bootstrap_dev_if_empty(&db).await?;

    // Load or create CA.
    let ca = Arc::new(crypto::ca::Ca::load_or_generate(
        &cfg.ca_cert_path,
        &cfg.ca_key_path,
    )?);

    let bus = Arc::new(bus::Bus::new(1024));

    let state = AppState {
        cfg: cfg.clone(),
        db,
        bus,
        ca,
    };

    let http = tokio::spawn(api::serve(state.clone()));
    let grpc = tokio::spawn(ingestion::serve(state.clone()));

    tokio::select! {
        r = http => r??,
        r = grpc => r??,
    }
    Ok(())
}
