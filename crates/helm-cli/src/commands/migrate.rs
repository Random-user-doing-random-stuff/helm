use clap::Parser;

#[derive(Parser)]
pub struct Args {
    /// Privileged migrator DB URL. Resolved in order: this flag,
    /// `$DATABASE_URL_MIGRATOR`, then `$DATABASE_URL`. Migrations run DDL
    /// (CREATE/ALTER/GRANT), so prefer the superuser/owner migrator role over
    /// the unprivileged `helm_app` runtime role where both are available.
    #[arg(long)]
    pub database_url: Option<String>,
    /// Directory containing migrations.
    #[arg(long, default_value = "db/migrations")]
    pub source: std::path::PathBuf,
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    let database_url = args
        .database_url
        .or_else(|| std::env::var("DATABASE_URL_MIGRATOR").ok())
        .or_else(|| std::env::var("DATABASE_URL").ok())
        .ok_or_else(|| {
            anyhow::anyhow!("set --database-url, DATABASE_URL_MIGRATOR, or DATABASE_URL")
        })?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&database_url)
        .await?;
    sqlx::migrate::Migrator::new(args.source)
        .await?
        .run(&pool)
        .await?;
    tracing::info!("migrations applied");
    Ok(())
}
