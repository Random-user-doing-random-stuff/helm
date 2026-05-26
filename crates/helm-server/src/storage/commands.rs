//! Command outbox + state transitions.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct CommandHistoryRow {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub error_message: Option<String>,
}

pub async fn history_for_device(
    pool: &PgPool,
    tenant_id: Uuid,
    device_id: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<CommandHistoryRow>> {
    sqlx::query_as::<_, CommandHistoryRow>(
        r#"SELECT id, kind::text AS kind, status::text AS status,
                  exit_code, created_at, completed_at,
                  stdout, stderr, error_message
             FROM helm.commands
            WHERE tenant_id = $1 AND device_id = $2
            ORDER BY created_at DESC
            LIMIT $3"#,
    )
    .bind(tenant_id)
    .bind(device_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

#[derive(Debug, sqlx::FromRow)]
pub struct OutboxRow {
    pub command_id: Uuid,
    pub kind: String,
    pub payload: serde_json::Value,
    pub signature: Vec<u8>,
    pub timeout_at: chrono::DateTime<chrono::Utc>,
}

/// Atomically claim up to `limit` pending commands for a device, marking
/// them as dispatched.
pub async fn claim_pending(
    pool: &PgPool,
    device_id: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<OutboxRow>> {
    let mut tx = pool.begin().await?;

    let rows = sqlx::query_as::<_, OutboxRow>(
        r#"SELECT c.id AS command_id, c.kind::text AS kind,
                  c.payload, c.signature, c.timeout_at
             FROM helm.commands c
             JOIN helm_internal.command_outbox o ON o.command_id = c.id
            WHERE o.device_id = $1
              AND o.deliver_after <= now()
              AND c.status = 'pending'
            ORDER BY o.enqueued_at
            LIMIT $2
              FOR UPDATE OF c SKIP LOCKED"#,
    )
    .bind(device_id)
    .bind(limit)
    .fetch_all(&mut *tx)
    .await?;

    if !rows.is_empty() {
        let ids: Vec<Uuid> = rows.iter().map(|r| r.command_id).collect();
        sqlx::query(
            r#"UPDATE helm.commands
                  SET status = 'dispatched', dispatched_at = now()
                WHERE id = ANY($1)"#,
        )
        .bind(&ids[..])
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            r#"UPDATE helm_internal.command_outbox
                  SET attempt_count = attempt_count + 1,
                      last_attempt_at = now()
                WHERE command_id = ANY($1)"#,
        )
        .bind(&ids[..])
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(rows)
}

pub async fn record_ack(
    pool: &PgPool,
    command_id: Uuid,
    state: &str,
    exit_code: Option<i32>,
    stdout: Option<&str>,
    stderr: Option<&str>,
    error: Option<&str>,
) -> sqlx::Result<()> {
    let (status_value, completed_at) = match state {
        "received" => ("acked", false),
        "running" => ("running", false),
        "succeeded" => ("succeeded", true),
        "failed" => ("failed", true),
        "rejected" => ("failed", true),
        _ => ("acked", false),
    };

    if completed_at {
        sqlx::query(
            r#"UPDATE helm.commands
                  SET status = $1::helm.command_status,
                      exit_code = $2, stdout = $3, stderr = $4, error_message = $5,
                      completed_at = now()
                WHERE id = $6"#,
        )
        .bind(status_value)
        .bind(exit_code)
        .bind(stdout)
        .bind(stderr)
        .bind(error)
        .bind(command_id)
        .execute(pool)
        .await?;

        // Remove from outbox.
        sqlx::query("DELETE FROM helm_internal.command_outbox WHERE command_id = $1")
            .bind(command_id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query(
            r#"UPDATE helm.commands
                  SET status = $1::helm.command_status,
                      acked_at = COALESCE(acked_at, now())
                WHERE id = $2"#,
        )
        .bind(status_value)
        .bind(command_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}
