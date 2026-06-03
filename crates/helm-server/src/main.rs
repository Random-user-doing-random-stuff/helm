use anyhow::Context;
use helm_core::telemetry;
use helm_server::{alerts, api, bus, config, crypto, ingestion, liveness, storage, AppState};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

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

    let state = AppState::new(cfg.clone(), db, bus, ca, signer);
    let shutdown = state.shutdown.clone();

    // Translate the first OS termination signal into a cancellation. Everything
    // else (HTTP, gRPC, alerts, live streams) watches `state.shutdown`.
    tokio::spawn({
        let shutdown = shutdown.clone();
        async move {
            shutdown_signal().await;
            tracing::info!("received shutdown signal — draining");
            shutdown.cancel();
        }
    });

    // Each task cancels the token when it returns, so a clean shutdown and an
    // early crash both propagate to the other two and we never leave a half-up
    // server running.
    let http = tokio::spawn(supervised(
        "http",
        shutdown.clone(),
        api::serve(state.clone()),
    ));
    let grpc = tokio::spawn(supervised(
        "grpc",
        shutdown.clone(),
        ingestion::serve(state.clone()),
    ));
    let alerts_task = tokio::spawn(supervised(
        "alerts",
        shutdown.clone(),
        alerts::run(state.clone()),
    ));
    let liveness_task = tokio::spawn(supervised(
        "liveness",
        shutdown.clone(),
        liveness::run(state.clone()),
    ));

    // Block here until shutdown is requested (by signal, or by any task exiting
    // — `supervised` cancels on the way out). During normal running this waits
    // forever.
    shutdown.cancelled().await;

    // Give the tasks a bounded window to finish draining; don't let a stuck
    // stream hang the process indefinitely.
    let grace = Duration::from_secs(cfg.shutdown_grace_seconds);
    match tokio::time::timeout(grace, async {
        tokio::join!(http, grpc, alerts_task, liveness_task)
    })
    .await
    {
        Ok((h, g, a, l)) => {
            h.context("http task panicked")??;
            g.context("grpc task panicked")??;
            a.context("alerts task panicked")??;
            l.context("liveness task panicked")??;
            tracing::info!("shutdown complete");
        }
        Err(_) => {
            tracing::warn!(
                grace_seconds = cfg.shutdown_grace_seconds,
                "grace period elapsed before all tasks drained — exiting anyway"
            );
        }
    }
    Ok(())
}

/// Run `fut`, then cancel `token` so the sibling tasks wind down too — whether
/// `fut` returned cleanly (graceful shutdown) or with an error (a crash that
/// should take the whole server down rather than limp along).
async fn supervised(
    name: &'static str,
    token: CancellationToken,
    fut: impl Future<Output = anyhow::Result<()>>,
) -> anyhow::Result<()> {
    let result = fut.await;
    match &result {
        Ok(()) => tracing::info!(task = name, "task stopped"),
        Err(e) => tracing::error!(task = name, error = %e, "task exited with error"),
    }
    token.cancel();
    result
}

/// Resolve on the first SIGINT (Ctrl-C) or SIGTERM (the orchestrator stop
/// signal). On non-Unix only Ctrl-C is available.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}
