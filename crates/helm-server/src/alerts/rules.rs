use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Rule {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub metric: String,
    pub operator: String,
    pub threshold: f64,
    pub window_seconds: i32,
    pub severity: String,
}

impl Rule {
    pub fn predicate_holds(&self, value: f64) -> bool {
        match self.operator.as_str() {
            ">" => value > self.threshold,
            ">=" => value >= self.threshold,
            "<" => value < self.threshold,
            "<=" => value <= self.threshold,
            "==" => (value - self.threshold).abs() < f64::EPSILON,
            _ => false,
        }
    }
}

pub async fn load(pool: &PgPool) -> sqlx::Result<Vec<Rule>> {
    sqlx::query_as::<_, Rule>(
        r#"SELECT id, tenant_id, name, metric, operator,
                  threshold, window_seconds, severity::text AS severity
             FROM helm.alert_rules
            WHERE enabled = true"#,
    )
    .fetch_all(pool)
    .await
}
