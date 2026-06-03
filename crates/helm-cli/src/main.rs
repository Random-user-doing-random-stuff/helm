use clap::{Parser, Subcommand};
use helm_core::telemetry;

mod commands;

#[derive(Parser)]
#[command(name = "helmctl", version, about = "Helm fleet admin tool")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// One-shot dev setup: migrations, CA, JWT secret, seed admin user.
    /// Idempotent — safe to re-run.
    Bootstrap(commands::bootstrap::Args),
    /// Generate a one-time enrollment token for a new device.
    Enroll(commands::enroll::Args),
    /// Apply pending database migrations.
    Migrate(commands::migrate::Args),
    /// Spawn N fake agents for load testing.
    FakeFleet(commands::fake_fleet::Args),
    /// Publish or list agent binaries for over-the-air updates.
    AgentRelease(commands::agent_release::Args),
    /// Show version.
    Version,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    telemetry::init("helmctl");
    let cli = Cli::parse();

    match cli.command {
        Cmd::Bootstrap(a) => commands::bootstrap::run(a).await,
        Cmd::Enroll(a) => commands::enroll::run(a).await,
        Cmd::Migrate(a) => commands::migrate::run(a).await,
        Cmd::FakeFleet(a) => commands::fake_fleet::run(a).await,
        Cmd::AgentRelease(a) => commands::agent_release::run(a).await,
        Cmd::Version => {
            println!("helmctl {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}
