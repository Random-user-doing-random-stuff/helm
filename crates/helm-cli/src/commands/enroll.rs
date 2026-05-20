use base64::Engine;
use clap::Parser;
use sha2::{Digest, Sha256};

#[derive(Parser)]
pub struct Args {
    /// Tenant slug.
    #[arg(long)]
    pub tenant: String,
    /// Optional hostname hint.
    #[arg(long)]
    pub hostname: Option<String>,
    /// Validity duration in hours.
    #[arg(long, default_value_t = 24)]
    pub ttl_hours: u32,
    /// Database URL (env DATABASE_URL).
    #[arg(long, env = "DATABASE_URL")]
    pub database_url: String,
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    // Generate a 256-bit token. Print to stdout; store SHA-256 in DB.
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| anyhow::anyhow!("getrandom: {e}"))?;
    let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf);
    let token_hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(2)
        .connect(&args.database_url)
        .await?;

    let tenant_id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM helm.tenants WHERE slug = $1")
        .bind(&args.tenant)
        .fetch_one(&pool)
        .await?;

    // For dev: use any owner as created_by.
    let user_id: uuid::Uuid = sqlx::query_scalar(
        "SELECT id FROM helm.users WHERE tenant_id = $1 AND role = 'owner' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(&pool)
    .await?;

    let expires = chrono::Utc::now() + chrono::Duration::hours(args.ttl_hours as i64);

    sqlx::query(
        r#"INSERT INTO helm.enrollment_tokens
            (tenant_id, created_by, token_hash, hostname_hint, expires_at)
            VALUES ($1, $2, $3, $4, $5)"#,
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(&token_hash[..])
    .bind(&args.hostname)
    .bind(expires)
    .execute(&pool)
    .await?;

    println!(
        "Enrollment token (give to device, expires in {} h):",
        args.ttl_hours
    );
    println!("{token}");
    Ok(())
}
