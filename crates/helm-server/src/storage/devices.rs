use helm_core::{DeviceId, TenantId};
use sqlx::PgPool;
use uuid::Uuid;

/// Lookup a device by cert fingerprint (mTLS identification path).
pub async fn find_by_cert_fingerprint(
    pool: &PgPool,
    fp: &str,
) -> sqlx::Result<Option<(Uuid, Uuid)>> {
    let row: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"SELECT id, tenant_id FROM helm.devices
            WHERE cert_fingerprint = $1 AND decommissioned_at IS NULL"#,
    )
    .bind(fp)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// Lookup by hostname within a tenant (insecure-dev identification path).
#[allow(dead_code)] // used by the future helmctl `device get` subcommand
pub async fn find_by_hostname(
    pool: &PgPool,
    tenant_id: Uuid,
    hostname: &str,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        r#"SELECT id FROM helm.devices
            WHERE tenant_id = $1 AND hostname = $2 AND decommissioned_at IS NULL"#,
    )
    .bind(tenant_id)
    .bind(hostname)
    .fetch_optional(pool)
    .await
}

/// Upsert a device by hostname (used by insecure-dev mode and fake-fleet).
pub async fn upsert_by_hostname(
    pool: &PgPool,
    tenant_id: Uuid,
    hostname: &str,
    agent_version: Option<&str>,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar(
        r#"INSERT INTO helm.devices (tenant_id, hostname, status, agent_version, enrolled_at, last_seen_at)
              VALUES ($1, $2, 'online', $3, now(), now())
           ON CONFLICT (tenant_id, hostname) DO UPDATE
              SET status = 'online',
                  agent_version = COALESCE(EXCLUDED.agent_version, helm.devices.agent_version),
                  last_seen_at = now(),
                  -- A device that reconnects is alive again: clear any prior
                  -- tombstone, otherwise it streams happily but stays hidden
                  -- from the (decommissioned_at IS NULL) fleet list forever.
                  decommissioned_at = NULL
           RETURNING id"#,
    )
    .bind(tenant_id)
    .bind(hostname)
    .bind(agent_version)
    .fetch_one(pool)
    .await
}

pub async fn touch_seen(pool: &PgPool, device_id: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        r#"UPDATE helm.devices
              SET last_seen_at = now(),
                  status = CASE WHEN status = 'offline' THEN 'online'::helm.device_status ELSE status END
            WHERE id = $1"#,
    )
    .bind(device_id)
    .execute(pool)
    .await
    .map(|_| ())
}

pub async fn insert_enrolled(
    pool: &PgPool,
    tenant_id: Uuid,
    hostname: &str,
    cert_fingerprint: &str,
    cert_expires_at: chrono::DateTime<chrono::Utc>,
    enrolled_by: Uuid,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar(
        r#"INSERT INTO helm.devices
            (tenant_id, hostname, cert_fingerprint, cert_issued_at, cert_expires_at,
             status, enrolled_at, enrolled_by, last_seen_at)
            VALUES ($1, $2, $3, now(), $4, 'online', now(), $5, now())
           ON CONFLICT (tenant_id, hostname) DO UPDATE
              SET cert_fingerprint = EXCLUDED.cert_fingerprint,
                  cert_issued_at = now(),
                  cert_expires_at = EXCLUDED.cert_expires_at,
                  status = 'online',
                  last_seen_at = now(),
                  -- Re-enrolling a decommissioned device revives it.
                  decommissioned_at = NULL
           RETURNING id"#,
    )
    .bind(tenant_id)
    .bind(hostname)
    .bind(cert_fingerprint)
    .bind(cert_expires_at)
    .bind(enrolled_by)
    .fetch_one(pool)
    .await
}

/// Rebind a device to a freshly-signed certificate (rotation). Scoped by
/// tenant + id so the rotating device can only ever replace its *own* cert,
/// and skips decommissioned devices. `cert_fingerprint` is UNIQUE, but we're
/// freeing the device's old fingerprint in the same statement so there's no
/// self-conflict. Returns true if a live row was updated.
pub async fn update_cert(
    pool: &PgPool,
    tenant_id: Uuid,
    device_id: Uuid,
    cert_fingerprint: &str,
    cert_expires_at: chrono::DateTime<chrono::Utc>,
) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.devices
              SET cert_fingerprint = $3,
                  cert_issued_at = now(),
                  cert_expires_at = $4,
                  last_seen_at = now()
            WHERE tenant_id = $1 AND id = $2 AND decommissioned_at IS NULL"#,
    )
    .bind(tenant_id)
    .bind(device_id)
    .bind(cert_fingerprint)
    .bind(cert_expires_at)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

#[derive(Debug, sqlx::FromRow)]
pub struct DeviceRow {
    pub id: Uuid,
    #[allow(dead_code)] // bound by sqlx; surfaced once we expose it via API
    pub tenant_id: Uuid,
    pub hostname: String,
    pub status: String,
    pub last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    pub agent_version: Option<String>,
    pub tags: serde_json::Value,
}

pub async fn list_for_tenant(pool: &PgPool, tenant: TenantId) -> sqlx::Result<Vec<DeviceRow>> {
    sqlx::query_as::<_, DeviceRow>(
        r#"SELECT id, tenant_id, hostname, status::text AS status,
                  last_seen_at, agent_version, tags
             FROM helm.devices
            WHERE tenant_id = $1 AND decommissioned_at IS NULL
            ORDER BY hostname"#,
    )
    .bind(tenant.as_uuid())
    .fetch_all(pool)
    .await
}

pub async fn get(pool: &PgPool, tenant: TenantId, id: DeviceId) -> sqlx::Result<Option<DeviceRow>> {
    sqlx::query_as::<_, DeviceRow>(
        r#"SELECT id, tenant_id, hostname, status::text AS status,
                  last_seen_at, agent_version, tags
             FROM helm.devices
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant.as_uuid())
    .bind(id.as_uuid())
    .fetch_optional(pool)
    .await
}
