use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug)]
pub struct InsertSample {
    pub device_id: Uuid,
    pub tenant_id: Uuid,
    pub ts: chrono::DateTime<chrono::Utc>,
    pub seq: i64,
    pub cpu_pct: Option<f32>,
    pub mem_pct: Option<f32>,
    pub disk_pct: Option<f32>,
    pub temp_cpu_c: Option<f32>,
    pub temp_max_c: Option<f32>,
    /// Reserved for the future raw-JSON column; not yet persisted.
    #[allow(dead_code)]
    pub raw: Option<serde_json::Value>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct MetricPoint {
    pub ts: chrono::DateTime<chrono::Utc>,
    pub cpu_pct: Option<f32>,
    pub mem_pct: Option<f32>,
    pub disk_pct: Option<f32>,
    pub temp_cpu_c: Option<f32>,
}

/// Last `window_minutes` of samples for one device, ordered oldest-first.
pub async fn recent_for_device(
    pool: &PgPool,
    device_id: Uuid,
    window_minutes: i64,
) -> sqlx::Result<Vec<MetricPoint>> {
    sqlx::query_as::<_, MetricPoint>(
        r#"SELECT ts, cpu_pct, mem_pct, disk_pct, temp_cpu_c
             FROM helm_metrics.metrics
            WHERE device_id = $1
              AND ts >= now() - ($2 * interval '1 minute')
            ORDER BY ts ASC"#,
    )
    .bind(device_id)
    .bind(window_minutes)
    .fetch_all(pool)
    .await
}

pub async fn insert_batch(pool: &PgPool, samples: &[InsertSample]) -> sqlx::Result<u64> {
    if samples.is_empty() {
        return Ok(0);
    }
    let mut qb = sqlx::QueryBuilder::new(
        "INSERT INTO helm_metrics.metrics
            (device_id, tenant_id, ts, seq, cpu_pct, mem_pct, disk_pct, temp_cpu_c, temp_max_c) ",
    );
    qb.push_values(samples, |mut b, s| {
        b.push_bind(s.device_id)
            .push_bind(s.tenant_id)
            .push_bind(s.ts)
            .push_bind(s.seq)
            .push_bind(s.cpu_pct)
            .push_bind(s.mem_pct)
            .push_bind(s.disk_pct)
            .push_bind(s.temp_cpu_c)
            .push_bind(s.temp_max_c);
    });
    qb.push(" ON CONFLICT (device_id, ts, seq) DO NOTHING");
    let result = qb.build().execute(pool).await?;
    Ok(result.rows_affected())
}
