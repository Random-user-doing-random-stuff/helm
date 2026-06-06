//! CRUD over `helm.users`, scoped to a single tenant.
//!
//! Admin/Owner can list, invite, change role, deactivate (soft-delete via
//! `deleted_at`), and reset password. They cannot self-delete or self-demote
//! below admin — those guards live in the route layer.

use crate::auth::password;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub full_name: Option<String>,
    pub role: String,
    pub totp_enabled: bool,
    pub last_login_at: Option<chrono::DateTime<chrono::Utc>>,
    pub failed_logins: i32,
    pub locked_until: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list(pool: &PgPool, tenant_id: Uuid) -> sqlx::Result<Vec<UserRow>> {
    sqlx::query_as::<_, UserRow>(
        r#"SELECT id, email::text AS email, full_name, role::text AS role,
                  totp_enabled, last_login_at, failed_logins, locked_until,
                  created_at, deleted_at
             FROM helm.users
            WHERE tenant_id = $1
            ORDER BY deleted_at IS NOT NULL, created_at DESC"#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
}

pub async fn get(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<Option<UserRow>> {
    sqlx::query_as::<_, UserRow>(
        r#"SELECT id, email::text AS email, full_name, role::text AS role,
                  totp_enabled, last_login_at, failed_logins, locked_until,
                  created_at, deleted_at
             FROM helm.users
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[derive(Debug)]
pub struct NewUser<'a> {
    pub tenant_id: Uuid,
    pub email: &'a str,
    pub full_name: Option<&'a str>,
    pub role: &'a str,
    /// Raw password (will be hashed here so it doesn't leak through call
    /// sites).
    pub password: &'a str,
}

pub async fn create(pool: &PgPool, u: NewUser<'_>) -> anyhow::Result<Uuid> {
    let hash = password::hash(u.password)?;
    let id = sqlx::query_scalar(
        r#"INSERT INTO helm.users (tenant_id, email, password_hash, full_name, role)
              VALUES ($1, $2, $3, $4, $5::helm.user_role)
           RETURNING id"#,
    )
    .bind(u.tenant_id)
    .bind(u.email)
    .bind(&hash)
    .bind(u.full_name)
    .bind(u.role)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

pub async fn set_role(pool: &PgPool, tenant_id: Uuid, id: Uuid, role: &str) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.users
              SET role = $3::helm.user_role
            WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL"#,
    )
    .bind(tenant_id)
    .bind(id)
    .bind(role)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

pub async fn deactivate(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.users
              SET deleted_at = now()
            WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL"#,
    )
    .bind(tenant_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

pub async fn reactivate(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.users
              SET deleted_at = NULL, failed_logins = 0, locked_until = NULL
            WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NOT NULL"#,
    )
    .bind(tenant_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

pub async fn reset_password(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    new_password: &str,
) -> anyhow::Result<bool> {
    let hash = password::hash(new_password)?;
    let n = sqlx::query(
        r#"UPDATE helm.users
              SET password_hash = $3, failed_logins = 0, locked_until = NULL
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant_id)
    .bind(id)
    .bind(&hash)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

/// Count of non-deleted admins/owners — used to forbid demoting the last one.
pub async fn count_admins(pool: &PgPool, tenant_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        r#"SELECT count(*) FROM helm.users
            WHERE tenant_id = $1
              AND deleted_at IS NULL
              AND role IN ('admin', 'owner')"#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
}

/// Atomically record a failed login attempt, locking the account for
/// `lock_seconds` once `max_failed` consecutive failures is reached. Returns the
/// new `(failed_logins, locked_until)`.
///
/// Done in a **single** SQL statement so concurrent failures can't race the
/// counter: a read-modify-write would let N parallel attempts all read `K` and
/// all write `K+1`, so a brute-forcer never trips the lock. An already-expired
/// lock is forgiven here — the attempt counts as `1`, not `threshold+1` — so a
/// user isn't instantly re-locked on their first mistake after a lockout lifts.
/// (Callers reject requests whose lock is still in the future before reaching
/// here, so `locked_until` is null or already in the past.)
pub async fn record_failed_login(
    pool: &PgPool,
    user_id: Uuid,
    max_failed: i32,
    lock_seconds: f64,
) -> sqlx::Result<(i32, Option<chrono::DateTime<chrono::Utc>>)> {
    sqlx::query_as(
        r#"UPDATE helm.users
              SET failed_logins = CASE
                      WHEN locked_until IS NOT NULL AND locked_until < now() THEN 1
                      ELSE failed_logins + 1
                  END,
                  locked_until = CASE
                      WHEN (CASE WHEN locked_until IS NOT NULL AND locked_until < now()
                                 THEN 1 ELSE failed_logins + 1 END) >= $2
                      THEN now() + make_interval(secs => $3)
                      ELSE NULL
                  END
            WHERE id = $1
           RETURNING failed_logins, locked_until"#,
    )
    .bind(user_id)
    .bind(max_failed)
    .bind(lock_seconds)
    .fetch_one(pool)
    .await
}
