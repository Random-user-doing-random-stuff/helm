use helm_core::telemetry;
use std::sync::Arc;

mod alerts;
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
    pub signer: Arc<crypto::signing::CommandSigner>,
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
    storage::bootstrap_dev_if_empty(&db).await?;

    let ca = Arc::new(crypto::ca::Ca::load_or_generate(
        &cfg.ca_cert_path,
        &cfg.ca_key_path,
    )?);

    let signer = Arc::new(crypto::signing::CommandSigner::load_or_generate(
        &cfg.command_signing_key_path,
    )?);
    tracing::info!(
        pubkey = %signer.verifying_key_hex(),
        "command signer ready"
    );

    let bus = Arc::new(bus::Bus::new(2048));

    let state = AppState {
        cfg: cfg.clone(),
        db,
        bus,
        ca,
        signer,
    };

    let http = tokio::spawn(api::serve(state.clone()));
    let grpc = tokio::spawn(ingestion::serve(state.clone()));
    let alerts = tokio::spawn(alerts::run(state.clone()));

    tokio::select! {
        r = http   => r??,
        r = grpc   => r??,
        r = alerts => r??,
    }
    Ok(())
}
