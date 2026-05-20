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
