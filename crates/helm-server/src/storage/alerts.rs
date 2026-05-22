use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct AlertRow {
    pub id: Uuid,
    pub device_id: Uuid,
    pub severity: String,
    pub state: String,
    pub title: String,
    pub trigger_value: Option<f64>,
    pub fired_at: chrono::DateTime<chrono::Utc>,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_recent(
    pool: &PgPool,
    tenant_id: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<AlertRow>> {
    sqlx::query_as::<_, AlertRow>(
        r#"SELECT id, device_id, severity::text AS severity, state::text AS state,
                  title, trigger_value, fired_at, resolved_at
             FROM helm.alerts
            WHERE tenant_id = $1
            ORDER BY fired_at DESC
            LIMIT $2"#,
    )
    .bind(tenant_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}
