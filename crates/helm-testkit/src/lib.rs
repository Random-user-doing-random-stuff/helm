//! Shared test fixtures and helpers.

use helm_core::{DeviceId, TenantId};
use sqlx::PgPool;

/// Insert a test tenant. Returns its id.
pub async fn make_tenant(pool: &PgPool, slug: &str) -> anyhow::Result<TenantId> {
    let id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO helm.tenants (slug, name, plan, max_devices)
              VALUES ($1, $2, 'unlimited', 1000)
           RETURNING id"#,
    )
    .bind(slug)
    .bind(slug)
    .fetch_one(pool)
    .await?;
    Ok(TenantId::from_uuid(id))
}

/// Insert a test device for a tenant.
pub async fn make_device(
    pool: &PgPool,
    tenant: TenantId,
    hostname: &str,
) -> anyhow::Result<DeviceId> {
    let id: uuid::Uuid = sqlx::query_scalar(
        r#"INSERT INTO helm.devices (tenant_id, hostname, status)
              VALUES ($1, $2, 'online')
           RETURNING id"#,
    )
    .bind(tenant.as_uuid())
    .bind(hostname)
    .fetch_one(pool)
    .await?;
    Ok(DeviceId::from_uuid(id))
}
