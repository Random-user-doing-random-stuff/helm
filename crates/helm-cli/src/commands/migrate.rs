use clap::Parser;

#[derive(Parser)]
pub struct Args {
    /// Migrations run DDL (CREATE/ALTER/GRANT), so this must be the
    /// privileged migrator role — NOT the unprivileged `helm_app` runtime
    /// role in `DATABASE_URL`, which can't create schemas or grant privileges.
    #[arg(long, env = "DATABASE_URL_MIGRATOR")]
    pub database_url: String,
    /// Directory containing migrations.
    #[arg(long, default_value = "db/migrations")]
    pub source: std::path::PathBuf,
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&args.database_url)
        .await?;
    sqlx::migrate::Migrator::new(args.source)
        .await?
        .run(&pool)
        .await?;
    tracing::info!("migrations applied");
    Ok(())
}
