//! CRUD over `helm.alert_rules`. The engine reloads rules every 30s, so
//! changes from the UI propagate without restart.

use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct AlertRuleRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: String,
    pub selector: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list(pool: &PgPool, tenant_id: Uuid) -> sqlx::Result<Vec<AlertRuleRow>> {
    sqlx::query_as::<_, AlertRuleRow>(
        r#"SELECT id, name, description, enabled, metric, operator,
                  threshold, window_seconds, severity::text AS severity,
                  selector, created_at, updated_at
             FROM helm.alert_rules
            WHERE tenant_id = $1
            ORDER BY created_at DESC"#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
}

pub async fn get(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<Option<AlertRuleRow>> {
    sqlx::query_as::<_, AlertRuleRow>(
        r#"SELECT id, name, description, enabled, metric, operator,
                  threshold, window_seconds, severity::text AS severity,
                  selector, created_at, updated_at
             FROM helm.alert_rules
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[derive(Debug)]
pub struct NewAlertRule<'a> {
    pub tenant_id: Uuid,
    pub created_by: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub enabled: bool,
    pub metric: &'a str,
    pub operator: &'a str,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: &'a str,
    pub selector: serde_json::Value,
}

pub async fn create(pool: &PgPool, r: NewAlertRule<'_>) -> sqlx::Result<Uuid> {
    sqlx::query_scalar(
        r#"INSERT INTO helm.alert_rules
              (tenant_id, created_by, name, description, enabled,
               metric, operator, threshold, window_seconds,
               severity, selector)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::helm.alert_severity, $11)
           RETURNING id"#,
    )
    .bind(r.tenant_id)
    .bind(r.created_by)
    .bind(r.name)
    .bind(r.description)
    .bind(r.enabled)
    .bind(r.metric)
    .bind(r.operator)
    .bind(r.threshold)
    .bind(r.window_seconds)
    .bind(r.severity)
    .bind(r.selector)
    .fetch_one(pool)
    .await
}

#[derive(Debug)]
pub struct UpdateAlertRule<'a> {
    pub tenant_id: Uuid,
    pub id: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub enabled: bool,
    pub metric: &'a str,
    pub operator: &'a str,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: &'a str,
    pub selector: serde_json::Value,
}

pub async fn update(pool: &PgPool, r: UpdateAlertRule<'_>) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.alert_rules
              SET name = $3, description = $4, enabled = $5,
                  metric = $6, operator = $7, threshold = $8,
                  window_seconds = $9, severity = $10::helm.alert_severity,
                  selector = $11, updated_at = now()
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(r.tenant_id)
    .bind(r.id)
    .bind(r.name)
    .bind(r.description)
    .bind(r.enabled)
    .bind(r.metric)
    .bind(r.operator)
    .bind(r.threshold)
    .bind(r.window_seconds)
    .bind(r.severity)
    .bind(r.selector)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}

pub async fn delete(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> sqlx::Result<bool> {
    let n = sqlx::query("DELETE FROM helm.alert_rules WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(n > 0)
}

pub async fn set_enabled(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    enabled: bool,
) -> sqlx::Result<bool> {
    let n = sqlx::query(
        r#"UPDATE helm.alert_rules
              SET enabled = $3, updated_at = now()
            WHERE tenant_id = $1 AND id = $2"#,
    )
    .bind(tenant_id)
    .bind(id)
    .bind(enabled)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
}
