use clap::Parser;

#[derive(Parser)]
pub struct Args {
    #[arg(long, env = "DATABASE_URL")]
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
