//! CRUD over `helm.scripts`. Pre-approved scripts shipped to agents via the
//! `run_script` command — the agent matches `script_hash` against
//! `/etc/fleet/scripts/` (compile-time allow-list on the agent side).
//!
//! Soft delete via `archived_at`. List endpoints filter it out by default.

use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct ScriptRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub content_hash: Vec<u8>,
    pub content: String,
    pub interpreter: String,
    pub timeout_seconds: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub fn hash_content(content: &str) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update(content.as_bytes());
    h.finalize().to_vec()
}

pub async fn list(
    pool: &PgPool,
    tenant_id: Uuid,
    include_archived: bool,
) -> sqlx::Result<Vec<ScriptRow>> {
    let q = if include_archived {
        r#"SELECT id, name, description, content_hash, content,
                  interpreter, timeout_seconds, created_at, archived_at
             FROM helm.scripts
            WHERE tenant_id = $1
            ORDER BY created_at DESC"#
    } else {
        r#"SELECT id, name, description, content_hash, content,
                  interpreter, timeout_seconds, created_at, archived_at
             FROM helm.scripts
            WHERE tenant_id = $1 AND archived_at IS NULL
            ORDER BY created_at DESC"#
    };
    sqlx::query_as::<_, ScriptRow>(q)
        .bind(tenant_id)
        .fetch_all(pool)
        .await
}

pub async fn get(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<Option<ScriptRow>> {
    sqlx::query_as::<_, ScriptRow>(
        r#"SELECT id, name, description, content_hash, content,
                  interpreter, timeout_seconds, created_at, archived_at
             FROM helm.scripts
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[derive(Debug)]
pub struct NewScript<'a> {
    pub tenant_id: Uuid,
    pub created_by: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub content: &'a str,
    pub interpreter: &'a str,
    pub timeout_seconds: i32,
}

pub async fn create(pool: &PgPool, s: NewScript<'_>) -> sqlx::Result<Uuid> {
    let hash = hash_content(s.content);
    sqlx::query_scalar(
        r#"INSERT INTO helm.scripts
              (tenant_id, created_by, name, description, content_hash,
               content, interpreter, timeout_seconds)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id"#,
    )
    .bind(s.tenant_id)
    .bind(s.created_by)
    .bind(s.name)
    .bind(s.description)
    .bind(&hash[..])
    .bind(s.content)
    .bind(s.interpreter)
    .bind(s.timeout_seconds)
    .fetch_one(pool)
    .await
}

#[derive(Debug)]
pub struct UpdateScript<'a> {
    pub tenant_id: Uuid,
    pub id: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub content: &'a str,
    pub interpreter: &'a str,
    pub timeout_seconds: i32,
}

pub async fn update(pool: &PgPool, s: UpdateScript<'_>) -> sqlx::Result<bool> {
    let hash = hash_content(s.content);
    let n = sqlx::query(
        r#"UPDATE helm.scripts
              SET name = $3, description = $4, content = $5,
                  content_hash = $6, interpreter = $7, timeout_seconds = $8
            WHERE tenant_id = $1 AND id = $2 AND archived_at IS NULL"#,
    )
    .bind(s.tenant_id)
    .bind(s.id)
    .bind(s.name)
    .bind(s.description)
    .bind(s.content)
    .bind(&hash[..])
    .bind(s.interpreter)
    .bind(s.timeout_seconds)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

/// Soft-delete (archive). Audit history of which scripts ran is preserved
/// by keeping the row.
pub async fn archive(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.scripts
              SET archived_at = now()
            WHERE tenant_id = $1 AND id = $2 AND archived_at IS NULL"#,
    )
    .bind(tenant_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_deterministic_and_32_bytes() {
        let a = hash_content("echo hi");
        let b = hash_content("echo hi");
        assert_eq!(a, b);
        assert_eq!(a.len(), 32);
    }

    #[test]
    fn hash_changes_with_content() {
        let a = hash_content("echo hi");
        let b = hash_content("echo bye");
        assert_ne!(a, b);
    }
}
