//! Repository over `helm.agent_binaries` — metadata for uploaded agent
//! binaries used by the `update_agent` flow (ADR-0005). The bytes themselves
//! live on disk (content-addressed by sha256); this table is the source of
//! truth for what's available and carries the Ed25519 manifest signature.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AgentBinaryRow {
    pub id: Uuid,
    pub version: String,
    pub arch: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub signature: Vec<u8>,
    pub uploaded_by: Option<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Insert (or replace) the binary for a (version, arch). Re-pushing the same
/// version+arch overwrites the row so a corrected upload doesn't need a manual
/// delete; the on-disk file is content-addressed so a new sha256 lands beside
/// the old one.
pub async fn upsert(
    pool: &PgPool,
    version: &str,
    arch: &str,
    sha256: &str,
    size_bytes: i64,
    signature: &[u8],
    uploaded_by: Option<Uuid>,
) -> sqlx::Result<AgentBinaryRow> {
    sqlx::query_as::<_, AgentBinaryRow>(
        r#"INSERT INTO helm.agent_binaries
               (version, arch, sha256, size_bytes, signature, uploaded_by)
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT (version, arch) DO UPDATE
               SET sha256 = EXCLUDED.sha256,
                   size_bytes = EXCLUDED.size_bytes,
                   signature = EXCLUDED.signature,
                   uploaded_by = EXCLUDED.uploaded_by,
                   created_at = now()
           RETURNING id, version, arch, sha256, size_bytes, signature, uploaded_by, created_at"#,
    )
    .bind(version)
    .bind(arch)
    .bind(sha256)
    .bind(size_bytes)
    .bind(signature)
    .bind(uploaded_by)
    .fetch_one(pool)
    .await
}

/// All known binaries, newest first. Used by `helmctl agent-release list` and
/// the dashboard's version picker.
pub async fn list(pool: &PgPool) -> sqlx::Result<Vec<AgentBinaryRow>> {
    sqlx::query_as::<_, AgentBinaryRow>(
        r#"SELECT id, version, arch, sha256, size_bytes, signature, uploaded_by, created_at
             FROM helm.agent_binaries
            ORDER BY created_at DESC"#,
    )
    .fetch_all(pool)
    .await
}

/// Look up a specific build. The download RPC and command dispatch use this to
/// resolve the binary for a device's advertised arch.
pub async fn get(pool: &PgPool, version: &str, arch: &str) -> sqlx::Result<Option<AgentBinaryRow>> {
    sqlx::query_as::<_, AgentBinaryRow>(
        r#"SELECT id, version, arch, sha256, size_bytes, signature, uploaded_by, created_at
             FROM helm.agent_binaries
            WHERE version = $1 AND arch = $2"#,
    )
    .bind(version)
    .bind(arch)
    .fetch_optional(pool)
    .await
}
