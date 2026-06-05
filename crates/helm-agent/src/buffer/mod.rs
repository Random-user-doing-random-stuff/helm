//! Offline-resilient buffer backed by SQLite (WAL mode).

use crate::collector::Sample;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

const SCHEMA: &str = include_str!("schema.sql");

#[derive(Debug, Clone)]
pub struct Pending {
    pub seq: i64,
    pub ts_ms: i64,
    pub cpu_pct: Option<f32>,
    pub mem_pct: Option<f32>,
    pub disk_pct: Option<f32>,
    pub temp_cpu_c: Option<f32>,
}

pub struct Buffer {
    conn: Mutex<Connection>,
}

impl Buffer {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn append(&self, sample: &Sample) -> anyhow::Result<i64> {
        let conn = self.conn.lock().expect("buffer mutex poisoned");
        conn.execute(
            r#"INSERT INTO pending_metrics
                (ts, cpu_pct, mem_pct, disk_pct, temp_cpu_c, payload_json)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)"#,
            params![
                sample.ts.timestamp_millis(),
                sample.cpu_pct,
                sample.mem_pct,
                sample.disk_pct,
                sample.temp_cpu_c,
                serde_json::to_string(&serde_json::json!({
                    "mem_used_bytes": sample.mem_used_bytes,
                    "mem_total_bytes": sample.mem_total_bytes,
                    "disk_used_bytes": sample.disk_used_bytes,
                    "disk_total_bytes": sample.disk_total_bytes,
                    "temp_max_c": sample.temp_max_c,
                    "uptime_seconds": sample.uptime_seconds,
                }))?,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Fetch up to `limit` unsent rows ordered by `seq`. Does NOT delete;
    /// rows are removed on `ack` after the server confirms persistence.
    pub fn drain(&self, limit: i64) -> anyhow::Result<Vec<Pending>> {
        let conn = self.conn.lock().expect("buffer mutex poisoned");
        let mut stmt = conn.prepare(
            r#"SELECT seq, ts, cpu_pct, mem_pct, disk_pct, temp_cpu_c
                 FROM pending_metrics
                ORDER BY seq
                LIMIT ?1"#,
        )?;
        let rows = stmt
            .query_map([limit], |r| {
                Ok(Pending {
                    seq: r.get(0)?,
                    ts_ms: r.get(1)?,
                    cpu_pct: r.get::<_, Option<f64>>(2)?.map(|v| v as f32),
                    mem_pct: r.get::<_, Option<f64>>(3)?.map(|v| v as f32),
                    disk_pct: r.get::<_, Option<f64>>(4)?.map(|v| v as f32),
                    temp_cpu_c: r.get::<_, Option<f64>>(5)?.map(|v| v as f32),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn ack(&self, up_to_seq: i64) -> anyhow::Result<usize> {
        let conn = self.conn.lock().expect("buffer mutex poisoned");
        let n = conn.execute(
            "DELETE FROM pending_metrics WHERE seq <= ?1",
            params![up_to_seq],
        )?;
        Ok(n)
    }

    #[allow(dead_code)] // exposed for diagnostics and future cap enforcement
    pub fn pending_count(&self) -> anyhow::Result<i64> {
        let conn = self.conn.lock().expect("buffer mutex poisoned");
        Ok(conn.query_row("SELECT COUNT(*) FROM pending_metrics", [], |r| r.get(0))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collector::Sample;

    fn fixture_sample() -> Sample {
        Sample {
            ts: chrono::Utc::now(),
            cpu_pct: 42.5,
            mem_used_bytes: 100,
            mem_total_bytes: 1000,
            mem_pct: 10.0,
            disk_used_bytes: 500,
            disk_total_bytes: 5000,
            disk_pct: 10.0,
            temp_cpu_c: Some(55.0),
            temp_max_c: Some(60.0),
            uptime_seconds: 3600,
        }
    }

    fn tmp_db() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("helm-buf-test-{}.db", uuid::Uuid::new_v4()))
    }

    #[test]
    fn append_increments_pending_count() {
        let p = tmp_db();
        let buf = Buffer::open(&p).unwrap();
        assert_eq!(buf.pending_count().unwrap(), 0);
        buf.append(&fixture_sample()).unwrap();
        buf.append(&fixture_sample()).unwrap();
        assert_eq!(buf.pending_count().unwrap(), 2);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn drain_returns_ordered_rows() {
        let p = tmp_db();
        let buf = Buffer::open(&p).unwrap();
        for _ in 0..5 {
            buf.append(&fixture_sample()).unwrap();
        }
        let rows = buf.drain(3).unwrap();
        assert_eq!(rows.len(), 3);
        // seq is monotonic-ascending.
        assert!(rows[0].seq < rows[1].seq);
        assert!(rows[1].seq < rows[2].seq);
        // Drain does NOT delete — count is still 5.
        assert_eq!(buf.pending_count().unwrap(), 5);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn ack_removes_only_up_to_seq() {
        let p = tmp_db();
        let buf = Buffer::open(&p).unwrap();
        for _ in 0..5 {
            buf.append(&fixture_sample()).unwrap();
        }
        let rows = buf.drain(10).unwrap();
        let ack_to = rows[2].seq; // ack the first three
        let removed = buf.ack(ack_to).unwrap();
        assert_eq!(removed, 3);
        assert_eq!(buf.pending_count().unwrap(), 2);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn persists_across_reopen() {
        let p = tmp_db();
        {
            let buf = Buffer::open(&p).unwrap();
            buf.append(&fixture_sample()).unwrap();
            buf.append(&fixture_sample()).unwrap();
        }
        let buf = Buffer::open(&p).unwrap();
        assert_eq!(buf.pending_count().unwrap(), 2);
        std::fs::remove_file(&p).ok();
    }
}
