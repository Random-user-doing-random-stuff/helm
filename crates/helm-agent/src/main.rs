use clap::Parser;
use helm_core::telemetry;

mod buffer;
mod collector;
mod commands;
mod config;
mod enrollment;
mod rotation;
mod supervisor;
mod transport;

#[derive(Parser, Debug)]
#[command(name = "helm-agent", version, about = "Helm fleet agent")]
struct Cli {
    /// Path to config file (TOML). Otherwise tries ./agent.toml,
    /// /etc/helm/agent.toml, then env vars (HELM_AGENT__*).
    #[arg(long, short, env = "HELM_AGENT_CONFIG")]
    config: Option<std::path::PathBuf>,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    telemetry::init("helm-agent");

    let cli = Cli::parse();
    let cfg = config::load(cli.config.as_deref())?;

    tracing::info!(
        server = %cfg.server_url,
        insecure = cfg.insecure,
        hostname = ?cfg.hostname,
        "starting agent"
    );

    // Bootstrap: enrollment runs once if cert missing AND token present.
    if !cfg.insecure && !cfg.cert_path.exists() {
        if let Some(token_path) = &cfg.enrollment_token_path {
            if token_path.exists() {
                tracing::info!("enrolling using token");
                enrollment::enroll(&cfg).await?;
            } else {
                anyhow::bail!(
                    "no client cert and no enrollment token. \
                     Generate one with `helmctl enroll --tenant <slug>`."
                );
            }
        } else {
            anyhow::bail!(
                "no client cert and no enrollment token path configured. \
                 Set HELM_AGENT__ENROLLMENT_TOKEN_PATH or run with insecure=true for dev."
            );
        }
    }

    supervisor::run(cfg).await
}
