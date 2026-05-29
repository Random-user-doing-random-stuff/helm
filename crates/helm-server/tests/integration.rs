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

use base64::Engine;
use helm_server::{bus::Bus, config::Config, crypto::ca::Ca, crypto::signing::CommandSigner, ingestion, storage, AppState};
use helm_proto::v1::EnrollRequest;
use rcgen::{CertificateParams, KeyPair};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::sync::{Arc, OnceLock};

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

// ── Enrollment: the load-bearing first-boot path ────────────────────────────
//
// Drives `ingestion::enroll::handle` directly with a real AppState (real
// Postgres + a throwaway CA) — the gRPC trait impl above it is a 6-line
// wrapper, so this covers the logic that actually matters: atomic token
// claim, CSR → cert signing, device persist, and token→device binding.
// The CSR is generated exactly the way `helm-agent` does (rcgen KeyPair +
// CertificateParams::new([hostname]).serialize_request), so the wire shape
// is genuine.

fn enroll_tmp_dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("helm-enroll-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Minimal AppState backed by the real test pool + a fresh on-disk CA and
/// command signer. Mirrors what `main.rs` assembles.
async fn enroll_state(pool: &PgPool) -> AppState {
    let d = enroll_tmp_dir();
    let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();
    let signer = CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap();
    let cfg = Config::load().expect("config defaults");
    AppState {
        cfg: Arc::new(cfg),
        db: pool.clone(),
        bus: Arc::new(Bus::new(64)),
        ca: Arc::new(ca),
        signer: Arc::new(signer),
    }
}

/// Insert an enrollment token the way `helmctl enroll` does — raw token
/// returned, SHA-256 stored — and return the raw token to hand to the
/// "agent". `ttl_hours` may be negative to produce an already-expired token.
async fn issue_enrollment_token(
    pool: &PgPool,
    tenant: uuid::Uuid,
    user: uuid::Uuid,
    ttl_hours: i64,
) -> String {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).unwrap();
    let token = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(buf);
    let hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();
    let expires = chrono::Utc::now() + chrono::Duration::hours(ttl_hours);
    sqlx::query(
        r#"INSERT INTO helm.enrollment_tokens
            (tenant_id, created_by, token_hash, expires_at)
            VALUES ($1, $2, $3, $4)"#,
    )
    .bind(tenant)
    .bind(user)
    .bind(&hash[..])
    .bind(expires)
    .execute(pool)
    .await
    .unwrap();
    token
}

/// Generate a CSR identically to `helm-agent::enrollment::enroll`.
fn agent_csr(hostname: &str) -> Vec<u8> {
    let key = KeyPair::generate().unwrap();
    let params = CertificateParams::new(vec![hostname.to_string()]).unwrap();
    params
        .serialize_request(&key)
        .unwrap()
        .pem()
        .unwrap()
        .into_bytes()
}

#[tokio::test]
#[ignore]
async fn enroll_signs_cert_and_persists_device() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;
    let state = enroll_state(&p).await;

    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let token = issue_enrollment_token(&p, tenant, user, 24).await;
    let token_hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();

    let resp = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token,
            hostname: hostname.clone(),
            csr_pem: agent_csr(&hostname),
            agent_version: "0.1.0".into(),
            ..Default::default()
        },
    )
    .await
    .expect("enrollment should succeed");

    // ── Response shape ──
    let device_id: uuid::Uuid = resp.device_id.parse().expect("device_id is a uuid");
    let cert = String::from_utf8(resp.cert_pem).unwrap();
    assert!(
        cert.contains("BEGIN CERTIFICATE") && cert.contains("END CERTIFICATE"),
        "cert_pem should be a signed certificate"
    );
    assert_eq!(
        String::from_utf8(resp.ca_bundle_pem).unwrap(),
        state.ca.cert_pem,
        "ca_bundle should be the issuing CA's own cert"
    );
    assert_eq!(
        resp.valid_for_seconds,
        state.cfg.device_cert_validity_days as i64 * 86_400
    );

    // ── Device row persisted in the right tenant, marked online ──
    let (db_tenant, db_host, status): (uuid::Uuid, String, String) = sqlx::query_as(
        "SELECT tenant_id, hostname, status::text FROM helm.devices WHERE id = $1",
    )
    .bind(device_id)
    .fetch_one(&p)
    .await
    .unwrap();
    assert_eq!(db_tenant, tenant);
    assert_eq!(db_host, hostname);
    assert_eq!(status, "online");

    // ── Token claimed (used_at set) and bound to the new device ──
    let (used_at, used_by): (Option<chrono::DateTime<chrono::Utc>>, Option<uuid::Uuid>) =
        sqlx::query_as(
            "SELECT used_at, used_by_device FROM helm.enrollment_tokens WHERE token_hash = $1",
        )
        .bind(&token_hash[..])
        .fetch_one(&p)
        .await
        .unwrap();
    assert!(used_at.is_some(), "token should be marked used");
    assert_eq!(used_by, Some(device_id), "token should bind to the device");
}

#[tokio::test]
#[ignore]
async fn enroll_rejects_replayed_token() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;
    let state = enroll_state(&p).await;

    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let token = issue_enrollment_token(&p, tenant, user, 24).await;

    // First enrollment claims the token.
    ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token.clone(),
            hostname: hostname.clone(),
            csr_pem: agent_csr(&hostname),
            ..Default::default()
        },
    )
    .await
    .expect("first enrollment succeeds");

    // Second enrollment with the same token must be rejected — the claim
    // is an atomic `used_at IS NULL` guard.
    let replay = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token,
            hostname: format!("pi-{}", uuid::Uuid::new_v4()),
            csr_pem: agent_csr("replay"),
            ..Default::default()
        },
    )
    .await;
    assert!(replay.is_err(), "a used token must not enroll a second device");
}

#[tokio::test]
#[ignore]
async fn enroll_rejects_expired_token() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;
    let state = enroll_state(&p).await;

    // Already expired one hour ago.
    let token = issue_enrollment_token(&p, tenant, user, -1).await;
    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let res = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token,
            hostname: hostname.clone(),
            csr_pem: agent_csr(&hostname),
            ..Default::default()
        },
    )
    .await;
    assert!(res.is_err(), "expired tokens must be rejected");
}

#[tokio::test]
#[ignore]
async fn enroll_rejects_unknown_and_malformed_requests() {
    let p = pool().await;
    let state = enroll_state(&p).await;

    // Unknown token (never inserted).
    let unknown = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: "totally-made-up".into(),
            hostname: "pi-x".into(),
            csr_pem: agent_csr("pi-x"),
            ..Default::default()
        },
    )
    .await;
    assert!(unknown.is_err(), "unknown token must be rejected");

    // Missing required fields — caught before any DB work.
    for req in [
        EnrollRequest { enrollment_token: String::new(), hostname: "h".into(), csr_pem: agent_csr("h"), ..Default::default() },
        EnrollRequest { enrollment_token: "t".into(), hostname: String::new(), csr_pem: agent_csr("h"), ..Default::default() },
        EnrollRequest { enrollment_token: "t".into(), hostname: "h".into(), csr_pem: Vec::new(), ..Default::default() },
    ] {
        assert!(
            ingestion::enroll::handle(&state, req).await.is_err(),
            "missing required field must be rejected"
        );
    }
}
