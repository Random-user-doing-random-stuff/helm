//! Read-only access to the current tenant. The user↔tenant relationship
//! is currently 1-to-1 (see `helm.users.tenant_id`); a tenant switcher
//! requires schema work (a `user_tenants` join table) — tracked in the
//! roadmap.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct TenantRow {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub plan: String,
    pub max_devices: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn get(pool: &PgPool, tenant_id: Uuid) -> sqlx::Result<Option<TenantRow>> {
    sqlx::query_as::<_, TenantRow>(
        r#"SELECT id, slug::text AS slug, name, plan, max_devices, created_at
             FROM helm.tenants
            WHERE id = $1 AND deleted_at IS NULL"#,
    )
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
}

/// Current device count for the tenant — used to render "73 / 100" on the
/// /settings/tenants page.
pub async fn device_count(pool: &PgPool, tenant_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        r#"SELECT count(*) FROM helm.devices
            WHERE tenant_id = $1
              AND status != 'decommissioned'"#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
}
