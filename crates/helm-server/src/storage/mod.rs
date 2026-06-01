//! Repository layer over PostgreSQL. Pure data access; no business logic.

pub mod agent_binaries;
pub mod alert_rules;
pub mod alerts;
pub mod audit;
pub mod commands;
pub mod devices;
pub mod metrics;
pub mod scripts;
pub mod tenants;
pub mod users;

use crate::auth::password;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(32)
        .min_connections(4)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(database_url)
        .await?;

    let row: (String,) =
        sqlx::query_as("SELECT extname FROM pg_extension WHERE extname = 'timescaledb'")
            .fetch_one(&pool)
            .await
            .map_err(|_| anyhow::anyhow!("timescaledb extension missing — run migrations"))?;
    tracing::info!(ext = %row.0, "db ready");

    Ok(pool)
}

/// On first boot of a fresh DB, create a `dev` tenant and `admin@helm.local`
/// with password `admin`. Idempotent: skips if the tenant already exists.
pub async fn bootstrap_dev_if_empty(pool: &PgPool) -> anyhow::Result<()> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM helm.tenants")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }

    let pw_hash = password::hash("admin")?;

    let mut tx = pool.begin().await?;
    let tenant_id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO helm.tenants (slug, name, plan, max_devices)
              VALUES ('dev', 'Development', 'unlimited', 10000)
           RETURNING id"#,
    )
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"INSERT INTO helm.users (tenant_id, email, password_hash, full_name, role)
              VALUES ($1, 'admin@helm.local', $2, 'Dev Admin', 'owner')"#,
    )
    .bind(tenant_id)
    .bind(&pw_hash)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    tracing::warn!(
        "auto-bootstrapped dev tenant — login admin@helm.local / admin (CHANGE IN PROD)"
    );
    Ok(())
}
