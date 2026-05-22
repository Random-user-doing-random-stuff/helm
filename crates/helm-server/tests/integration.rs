//! Integration tests against a real Postgres + TimescaleDB instance.
//!
//! Gating: every test is `#[ignore]`'d by default and only runs if
//! `HELM_TEST_DATABASE_URL` is set. To run locally:
//!
//! ```text
//! docker compose -f deploy/compose/docker-compose.yml up -d postgres
//! cargo run -p helm-cli -- migrate --database-url \
//!   postgres://postgres:postgres@localhost:5433/helm
//! HELM_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:5433/helm \
//!   cargo test -p helm-server --features integration --test integration -- --ignored
//! ```
//!
//! In CI we point HELM_TEST_DATABASE_URL at the Postgres service.

#![cfg(feature = "integration")]

use helm_server::storage;
use sqlx::PgPool;
use std::sync::OnceLock;

/// Single connection pool shared across tests. We don't reset the schema
/// between tests — each test isolates itself by inserting tenants with a
/// random slug and only reading rows it owns.
async fn pool() -> PgPool {
    static URL: OnceLock<String> = OnceLock::new();
    let url = URL.get_or_init(|| {
        std::env::var("HELM_TEST_DATABASE_URL")
            .expect("set HELM_TEST_DATABASE_URL to run integration tests")
    });
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(url)
        .await
        .expect("failed to connect to HELM_TEST_DATABASE_URL")
}

async fn make_tenant(pool: &PgPool) -> uuid::Uuid {
    let slug = format!("test-{}", uuid::Uuid::new_v4());
    sqlx::query_scalar(
        r#"INSERT INTO helm.tenants (slug, name, plan, max_devices)
              VALUES ($1, $1, 'unlimited', 1000)
           RETURNING id"#,
    )
    .bind(&slug)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn make_user(pool: &PgPool, tenant_id: uuid::Uuid) -> uuid::Uuid {
    let email = format!("u-{}@helm.test", uuid::Uuid::new_v4());
    sqlx::query_scalar(
        r#"INSERT INTO helm.users (tenant_id, email, password_hash, role)
              VALUES ($1, $2, 'x', 'owner')
           RETURNING id"#,
    )
    .bind(tenant_id)
    .bind(&email)
    .fetch_one(pool)
    .await
    .unwrap()
}

// ── Devices: upsert + list ──────────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn upsert_by_hostname_roundtrips() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;

    let id1 = storage::devices::upsert_by_hostname(&p, tenant, "pi-001", Some("0.1.0"))
        .await
        .unwrap();
    let id2 = storage::devices::upsert_by_hostname(&p, tenant, "pi-001", Some("0.2.0"))
        .await
        .unwrap();
    assert_eq!(id1, id2, "second upsert returns the same row");

    let rows = storage::devices::list_for_tenant(&p, helm_core::TenantId::from_uuid(tenant))
        .await
        .unwrap();
    let row = rows.iter().find(|r| r.id == id1).unwrap();
    assert_eq!(row.hostname, "pi-001");
    assert_eq!(row.agent_version.as_deref(), Some("0.2.0"));
}

#[tokio::test]
#[ignore]
async fn list_for_tenant_is_filtered_by_tenant() {
    let p = pool().await;
    let t1 = make_tenant(&p).await;
    let t2 = make_tenant(&p).await;

    storage::devices::upsert_by_hostname(&p, t1, "in-t1", None)
        .await
        .unwrap();
    storage::devices::upsert_by_hostname(&p, t2, "in-t2", None)
        .await
        .unwrap();

    let rows = storage::devices::list_for_tenant(&p, helm_core::TenantId::from_uuid(t1))
        .await
        .unwrap();
    assert!(rows.iter().any(|r| r.hostname == "in-t1"));
    assert!(!rows.iter().any(|r| r.hostname == "in-t2"));
}

// ── Metrics: hypertable insert + windowed read ──────────────────────────────

#[tokio::test]
#[ignore]
async fn metrics_insert_then_read_in_window() {
    use storage::metrics::InsertSample;
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let device = storage::devices::upsert_by_hostname(&p, tenant, "metric-host", None)
        .await
        .unwrap();

    let now = chrono::Utc::now();
    let samples: Vec<InsertSample> = (0..5)
        .map(|i| InsertSample {
            device_id: device,
            tenant_id: tenant,
            ts: now - chrono::Duration::seconds(i * 30),
            seq: i + 1,
            cpu_pct: Some(10.0 + i as f32),
            mem_pct: Some(20.0 + i as f32),
            disk_pct: Some(30.0),
            temp_cpu_c: Some(55.0),
            temp_max_c: Some(60.0),
            raw: None,
        })
        .collect();

    let inserted = storage::metrics::insert_batch(&p, &samples).await.unwrap();
    assert_eq!(inserted, 5);

    let series = storage::metrics::recent_for_device(&p, device, 5)
        .await
        .unwrap();
    assert_eq!(
        series.len(),
        5,
        "all 5 samples are within a 5-minute window"
    );

    // Ordered oldest-first.
    let ts0 = series[0].ts;
    let ts_last = series.last().unwrap().ts;
    assert!(ts0 <= ts_last);
}

// ── Audit log: hash chain ───────────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn audit_log_chains_hashes_per_tenant() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;

    for i in 0..3 {
        sqlx::query(
            r#"INSERT INTO helm.audit_log
                (tenant_id, actor_user_id, action, payload)
                VALUES ($1, $2, 'login', $3::jsonb)"#,
        )
        .bind(tenant)
        .bind(user)
        .bind(format!("{{\"seq\":{i}}}"))
        .execute(&p)
        .await
        .unwrap();
    }

    let rows: Vec<(i64, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        r#"SELECT id, prev_hash, entry_hash
             FROM helm.audit_log
            WHERE tenant_id = $1
            ORDER BY id ASC"#,
    )
    .bind(tenant)
    .fetch_all(&p)
    .await
    .unwrap();

    assert_eq!(rows.len(), 3);

    // First entry: prev_hash is the genesis 0x00 byte.
    assert_eq!(rows[0].1, vec![0u8]);

    // Each subsequent row's prev_hash equals the previous row's entry_hash.
    assert_eq!(rows[1].1, rows[0].2, "chain broken between row 1 and row 2");
    assert_eq!(rows[2].1, rows[1].2, "chain broken between row 2 and row 3");

    // entry_hash is a SHA-256, 32 bytes.
    for r in &rows {
        assert_eq!(r.2.len(), 32);
    }
}

#[tokio::test]
#[ignore]
async fn audit_log_rejects_update_and_delete() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;

    let id: i64 = sqlx::query_scalar(
        r#"INSERT INTO helm.audit_log (tenant_id, actor_user_id, action)
              VALUES ($1, $2, 'login')
           RETURNING id"#,
    )
    .bind(tenant)
    .bind(user)
    .fetch_one(&p)
    .await
    .unwrap();

    // UPDATE must be rejected by the trigger.
    let upd = sqlx::query("UPDATE helm.audit_log SET action = 'logout' WHERE id = $1")
        .bind(id)
        .execute(&p)
        .await;
    assert!(upd.is_err(), "trigger should reject UPDATE on audit_log");

    let del = sqlx::query("DELETE FROM helm.audit_log WHERE id = $1")
        .bind(id)
        .execute(&p)
        .await;
    assert!(del.is_err(), "trigger should reject DELETE on audit_log");
}

// ── Alerts: list with dedup_key uniqueness ──────────────────────────────────

#[tokio::test]
#[ignore]
async fn alerts_list_recent_is_tenant_scoped_and_ordered() {
    let p = pool().await;
    let t1 = make_tenant(&p).await;
    let t2 = make_tenant(&p).await;
    let d_in_t1 = storage::devices::upsert_by_hostname(&p, t1, "a", None)
        .await
        .unwrap();
    let d_in_t2 = storage::devices::upsert_by_hostname(&p, t2, "b", None)
        .await
        .unwrap();

    for (tenant, device, key) in [
        (t1, d_in_t1, "k1"),
        (t1, d_in_t1, "k2"),
        (t2, d_in_t2, "k3"),
    ] {
        sqlx::query(
            r#"INSERT INTO helm.alerts
                (tenant_id, device_id, severity, state, title, dedup_key)
                VALUES ($1, $2, 'warn', 'firing', 'cpu high', $3)"#,
        )
        .bind(tenant)
        .bind(device)
        .bind(key)
        .execute(&p)
        .await
        .unwrap();
    }

    let t1_rows = storage::alerts::list_recent(&p, t1, 50).await.unwrap();
    assert_eq!(t1_rows.len(), 2, "alerts must be scoped to the tenant");

    // Most recent first.
    assert!(t1_rows[0].fired_at >= t1_rows[1].fired_at);
}
