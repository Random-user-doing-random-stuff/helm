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
use helm_proto::v1::EnrollRequest;
use helm_server::{
    bus::Bus, config::Config, crypto::ca::Ca, crypto::signing::CommandSigner, ingestion, storage,
    AppState,
};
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
async fn upsert_revives_a_decommissioned_device() {
    // Regression: a real Pi that had been decommissioned kept reconnecting but
    // stayed hidden, because the reconnect upsert set status='online' yet never
    // cleared decommissioned_at (and the fleet list filters it out). A
    // returning device must resurrect.
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let hostname = format!("pi-{}", uuid::Uuid::new_v4());

    let id = storage::devices::upsert_by_hostname(&p, tenant, &hostname, Some("0.1.0"))
        .await
        .unwrap();

    // Tombstone it (as the decommission action / our psql one-liner does).
    sqlx::query("UPDATE helm.devices SET decommissioned_at = now() WHERE id = $1")
        .bind(id)
        .execute(&p)
        .await
        .unwrap();
    let tid = helm_core::TenantId::from_uuid(tenant);
    assert!(
        !storage::devices::list_for_tenant(&p, tid)
            .await
            .unwrap()
            .iter()
            .any(|r| r.id == id),
        "decommissioned device should be hidden from the fleet list"
    );

    // Agent reconnects → same upsert path → should revive.
    let id2 = storage::devices::upsert_by_hostname(&p, tenant, &hostname, Some("0.1.0"))
        .await
        .unwrap();
    assert_eq!(id2, id, "revived in place, not a new row");

    let (decommissioned_at, status): (Option<chrono::DateTime<chrono::Utc>>, String) =
        sqlx::query_as("SELECT decommissioned_at, status::text FROM helm.devices WHERE id = $1")
            .bind(id)
            .fetch_one(&p)
            .await
            .unwrap();
    assert!(decommissioned_at.is_none(), "tombstone must be cleared");
    assert_eq!(status, "online");
    assert!(
        storage::devices::list_for_tenant(&p, tid)
            .await
            .unwrap()
            .iter()
            .any(|r| r.id == id),
        "revived device should be back in the fleet list"
    );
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
    AppState::new(
        Arc::new(cfg),
        pool.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(ca),
        Arc::new(signer),
    )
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
    let (db_tenant, db_host, status): (uuid::Uuid, String, String) =
        sqlx::query_as("SELECT tenant_id, hostname, status::text FROM helm.devices WHERE id = $1")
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
    assert!(
        replay.is_err(),
        "a used token must not enroll a second device"
    );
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
        EnrollRequest {
            enrollment_token: String::new(),
            hostname: "h".into(),
            csr_pem: agent_csr("h"),
            ..Default::default()
        },
        EnrollRequest {
            enrollment_token: "t".into(),
            hostname: String::new(),
            csr_pem: agent_csr("h"),
            ..Default::default()
        },
        EnrollRequest {
            enrollment_token: "t".into(),
            hostname: "h".into(),
            csr_pem: Vec::new(),
            ..Default::default()
        },
    ] {
        assert!(
            ingestion::enroll::handle(&state, req).await.is_err(),
            "missing required field must be rejected"
        );
    }
}

// ── mTLS transport: the wire-level enforcement ──────────────────────────────
//
// Boots the real gRPC server with `ServerTlsConfig` (CA-signed leaf +
// client-CA root) on an ephemeral port, then proves the keystone: a client
// presenting a CA-signed (enrolled) cert is accepted, and a client with no
// cert is rejected by the handshake. This is the first time the mTLS path is
// exercised end to end — the agent half (ClientTlsConfig) was already wired.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn mtls_requires_a_ca_signed_client_cert() {
    use helm_proto::v1::agent_service_client::AgentServiceClient;
    use helm_proto::v1::agent_service_server::AgentServiceServer;
    use helm_proto::v1::AgentMessage;
    use helm_server::ingestion::{server_tls, AgentSvc};
    use tonic::transport::server::TcpIncoming;
    use tonic::transport::{Certificate, ClientTlsConfig, Endpoint, Identity, Server};

    // Pick rustls' crypto provider explicitly (both ring + aws-lc-rs are in
    // the graph). Idempotent; the server installs the same one, this covers
    // the client side + any race with the server task.
    let _ = rustls::crypto::ring::default_provider().install_default();

    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;

    // CA + the server's own leaf, on disk.
    let d = enroll_tmp_dir();
    let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();
    let (srv_cert, srv_key) = ca
        .issue_server_identity(&["localhost".into(), "127.0.0.1".into()], 825)
        .unwrap();
    std::fs::write(d.join("server.crt"), &srv_cert).unwrap();
    std::fs::write(d.join("server.key"), &srv_key).unwrap();
    let ca_cert_pem = ca.cert_pem.clone();

    // mTLS AppState: insecure off, TLS paths pointed at the leaf we just wrote.
    let mut cfg = Config::load().expect("config");
    cfg.insecure = false;
    cfg.ca_cert_path = d.join("ca.crt");
    cfg.tls_cert_path = d.join("server.crt");
    cfg.tls_key_path = d.join("server.key");
    let state = AppState::new(
        Arc::new(cfg),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(ca),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );

    // Enrol a device → its signed client cert. Keep the agent keypair so we
    // can present (cert, key) as the client identity.
    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let agent_key = KeyPair::generate().unwrap();
    let agent_key_pem = agent_key.serialize_pem();
    let csr = {
        let params = CertificateParams::new(vec![hostname.clone()]).unwrap();
        params.serialize_request(&agent_key).unwrap().pem().unwrap()
    };
    let token = issue_enrollment_token(&p, tenant, user, 24).await;
    let client_cert_pem = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token,
            hostname: hostname.clone(),
            csr_pem: csr.into_bytes(),
            ..Default::default()
        },
    )
    .await
    .expect("enroll")
    .cert_pem;

    // Boot the mTLS gRPC server on an ephemeral port.
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = incoming.local_addr().unwrap();
    let tls = server_tls(&state).unwrap();
    tokio::spawn(async move {
        Server::builder()
            .tls_config(tls)
            .unwrap()
            .add_service(AgentServiceServer::new(AgentSvc::new(state)))
            .serve_with_incoming(incoming)
            .await
            .ok();
    });
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;

    let url = format!("https://127.0.0.1:{}", addr.port());
    // Empty outbound stream — we only need the `stream()` call to resolve,
    // which happens once the server's handler runs `identify` and returns
    // response headers. That's the mTLS gate.
    let empty = || tokio_stream::iter(Vec::<AgentMessage>::new());

    // (a) enrolled cert → accepted.
    let good = ClientTlsConfig::new()
        .identity(Identity::from_pem(
            client_cert_pem.clone(),
            agent_key_pem.clone().into_bytes(),
        ))
        .ca_certificate(Certificate::from_pem(ca_cert_pem.clone()))
        .domain_name("localhost");
    let ch = Endpoint::from_shared(url.clone())
        .unwrap()
        .tls_config(good)
        .unwrap()
        .connect()
        .await
        .expect("mTLS connect with an enrolled cert should succeed");
    let opened = AgentServiceClient::new(ch).stream(empty()).await;
    assert!(
        opened.is_ok(),
        "server should accept a stream from an enrolled client cert: {opened:?}"
    );

    // (b) no client cert → rejected (handshake or first RPC fails).
    let no_id = ClientTlsConfig::new()
        .ca_certificate(Certificate::from_pem(ca_cert_pem))
        .domain_name("localhost");
    let res = Endpoint::from_shared(url)
        .unwrap()
        .tls_config(no_id)
        .unwrap()
        .connect()
        .await;
    let rejected = match res {
        Ok(ch) => AgentServiceClient::new(ch).stream(empty()).await.is_err(),
        Err(_) => true,
    };
    assert!(
        rejected,
        "server must reject a client presenting no certificate"
    );

    std::fs::remove_dir_all(&d).ok();
}

// ── Cert rotation ────────────────────────────────────────────────────────────
//
// Rotation re-signs a CSR for an already-authenticated device and rebinds the
// device row to the new fingerprint. The first test drives the handler
// directly (DB + audit effects); the second proves the rebind end-to-end over
// real mTLS — the rotated cert identifies the device and the pre-rotation cert
// stops doing so.

#[tokio::test]
#[ignore]
async fn rotate_cert_rebinds_device_and_audits() {
    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;
    let state = enroll_state(&p).await;

    // Enrol → initial fingerprint.
    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let token = issue_enrollment_token(&p, tenant, user, 24).await;
    let device_id: uuid::Uuid = ingestion::enroll::handle(
        &state,
        EnrollRequest {
            enrollment_token: token,
            hostname: hostname.clone(),
            csr_pem: agent_csr(&hostname),
            ..Default::default()
        },
    )
    .await
    .expect("enroll")
    .device_id
    .parse()
    .unwrap();

    let fp_before: String =
        sqlx::query_scalar("SELECT cert_fingerprint FROM helm.devices WHERE id = $1")
            .bind(device_id)
            .fetch_one(&p)
            .await
            .unwrap();

    // Rotate with a brand-new CSR.
    let resp = ingestion::rotate::handle(
        &state,
        tenant,
        device_id,
        helm_proto::v1::RotateCertRequest {
            csr_pem: agent_csr(&hostname),
            agent_version: "9.9.9".into(),
        },
    )
    .await
    .expect("rotation should succeed");

    assert!(
        String::from_utf8(resp.cert_pem)
            .unwrap()
            .contains("BEGIN CERTIFICATE"),
        "rotation returns a signed cert"
    );
    assert_eq!(
        resp.valid_for_seconds,
        state.cfg.device_cert_validity_days as i64 * 86_400
    );

    // Device rebound to a new fingerprint, expiry pushed into the future.
    let (fp_after, expires): (String, chrono::DateTime<chrono::Utc>) =
        sqlx::query_as("SELECT cert_fingerprint, cert_expires_at FROM helm.devices WHERE id = $1")
            .bind(device_id)
            .fetch_one(&p)
            .await
            .unwrap();
    assert_ne!(fp_after, fp_before, "fingerprint must change on rotation");
    assert_eq!(fp_after.len(), 64, "sha-256 hex fingerprint");
    assert!(
        expires > chrono::Utc::now(),
        "expiry refreshed into the future"
    );

    // A cert_rotated audit row landed for this device, with no human actor.
    let (action, actor): (String, Option<uuid::Uuid>) = sqlx::query_as(
        r#"SELECT action::text, actor_user_id FROM helm.audit_log
            WHERE target_id = $1 AND action = 'cert_rotated'
            ORDER BY id DESC LIMIT 1"#,
    )
    .bind(device_id)
    .fetch_one(&p)
    .await
    .expect("a cert_rotated audit row should exist");
    assert_eq!(action, "cert_rotated");
    assert!(actor.is_none(), "agent-driven rotation has no human actor");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn rotate_cert_over_mtls_rebinds_identity() {
    use helm_proto::v1::agent_service_client::AgentServiceClient;
    use helm_proto::v1::agent_service_server::AgentServiceServer;
    use helm_proto::v1::{AgentMessage, RotateCertRequest};
    use helm_server::ingestion::{server_tls, AgentSvc};
    use tonic::transport::server::TcpIncoming;
    use tonic::transport::{Certificate, ClientTlsConfig, Endpoint, Identity, Server};

    let _ = rustls::crypto::ring::default_provider().install_default();

    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let user = make_user(&p, tenant).await;

    // CA + server leaf on disk.
    let d = enroll_tmp_dir();
    let ca = Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap();
    let (srv_cert, srv_key) = ca
        .issue_server_identity(&["localhost".into(), "127.0.0.1".into()], 825)
        .unwrap();
    std::fs::write(d.join("server.crt"), &srv_cert).unwrap();
    std::fs::write(d.join("server.key"), &srv_key).unwrap();
    let ca_cert_pem = ca.cert_pem.clone();

    let mut cfg = Config::load().expect("config");
    cfg.insecure = false;
    cfg.ca_cert_path = d.join("ca.crt");
    cfg.tls_cert_path = d.join("server.crt");
    cfg.tls_key_path = d.join("server.key");
    let state = AppState::new(
        Arc::new(cfg),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(ca),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );

    // Enrol → original client identity (cert + matching key).
    let hostname = format!("pi-{}", uuid::Uuid::new_v4());
    let old_key = KeyPair::generate().unwrap();
    let old_key_pem = old_key.serialize_pem();
    let old_csr = CertificateParams::new(vec![hostname.clone()])
        .unwrap()
        .serialize_request(&old_key)
        .unwrap()
        .pem()
        .unwrap();
    let token = issue_enrollment_token(&p, tenant, user, 24).await;
    let old_cert_pem = String::from_utf8(
        ingestion::enroll::handle(
            &state,
            EnrollRequest {
                enrollment_token: token,
                hostname: hostname.clone(),
                csr_pem: old_csr.into_bytes(),
                ..Default::default()
            },
        )
        .await
        .expect("enroll")
        .cert_pem,
    )
    .unwrap();

    // Boot the mTLS server on an ephemeral port.
    let incoming = TcpIncoming::bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let addr = incoming.local_addr().unwrap();
    let tls = server_tls(&state).unwrap();
    tokio::spawn(async move {
        Server::builder()
            .tls_config(tls)
            .unwrap()
            .add_service(AgentServiceServer::new(AgentSvc::new(state)))
            .serve_with_incoming(incoming)
            .await
            .ok();
    });
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    let url = format!("https://127.0.0.1:{}", addr.port());

    // Synchronous endpoint builder (avoids async-closure lifetime gymnastics);
    // `.connect().await` at each call site.
    let ep = |cert: Vec<u8>, key: Vec<u8>| {
        let tls = ClientTlsConfig::new()
            .identity(Identity::from_pem(cert, key))
            .ca_certificate(Certificate::from_pem(ca_cert_pem.clone()))
            .domain_name("localhost");
        Endpoint::from_shared(url.clone())
            .unwrap()
            .tls_config(tls)
            .unwrap()
    };

    // Rotate over mTLS, presenting the CURRENT (enrolled) cert.
    let new_key = KeyPair::generate().unwrap();
    let new_key_pem = new_key.serialize_pem();
    let new_csr = CertificateParams::new(vec![hostname.clone()])
        .unwrap()
        .serialize_request(&new_key)
        .unwrap()
        .pem()
        .unwrap();
    let ch = ep(
        old_cert_pem.clone().into_bytes(),
        old_key_pem.clone().into_bytes(),
    )
    .connect()
    .await
    .expect("connect with enrolled cert");
    let new_cert_pem = String::from_utf8(
        AgentServiceClient::new(ch)
            .rotate_cert(RotateCertRequest {
                csr_pem: new_csr.into_bytes(),
                agent_version: "1.2.3".into(),
            })
            .await
            .expect("rotate_cert RPC should succeed")
            .into_inner()
            .cert_pem,
    )
    .unwrap();
    assert_ne!(new_cert_pem, old_cert_pem, "rotation returns a fresh cert");

    let empty = || tokio_stream::iter(Vec::<AgentMessage>::new());

    // (a) rotated cert identifies the device → stream opens.
    let ch_new = ep(new_cert_pem.into_bytes(), new_key_pem.into_bytes())
        .connect()
        .await
        .expect("connect with rotated cert");
    assert!(
        AgentServiceClient::new(ch_new)
            .stream(empty())
            .await
            .is_ok(),
        "the rotated cert must identify the device"
    );

    // (b) pre-rotation cert still handshakes (same CA) but no longer maps to a
    // device — its fingerprint was rebound away.
    let ch_old = ep(old_cert_pem.into_bytes(), old_key_pem.into_bytes())
        .connect()
        .await
        .expect("old cert still handshakes against the same CA");
    assert!(
        AgentServiceClient::new(ch_old)
            .stream(empty())
            .await
            .is_err(),
        "the pre-rotation cert must no longer identify the device"
    );

    std::fs::remove_dir_all(&d).ok();
}

// ── Hardening: ingestion rate limiting ───────────────────────────────────────
//
// The per-device token bucket guards the gRPC RPCs. We drive `AgentSvc::enroll`
// in-process (no listener needed) with a tiny burst and no refill, and assert
// that once the burst is spent the limiter rejects with RESOURCE_EXHAUSTED —
// distinct from the INVALID_ARGUMENT the bogus token would otherwise produce,
// which proves the limiter fires *before* the enrollment logic.

#[tokio::test]
#[ignore]
async fn ingestion_rate_limit_rejects_after_burst() {
    use helm_proto::v1::agent_service_server::AgentService;
    use helm_server::ingestion::AgentSvc;
    use tonic::{Code, Request};

    let p = pool().await;

    let d = enroll_tmp_dir();
    let mut cfg = Config::load().expect("config");
    cfg.insecure = true;
    cfg.grpc_rate_limit_burst = 2;
    cfg.grpc_rate_limit_per_sec = 0.0; // no refill within the test
    let state = AppState::new(
        Arc::new(cfg),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap()),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );
    let svc = AgentSvc::new(state);

    let hostname = format!("rl-{}", uuid::Uuid::new_v4());
    let mk = || {
        Request::new(EnrollRequest {
            enrollment_token: "definitely-not-a-real-token".into(),
            hostname: hostname.clone(),
            csr_pem: b"not-a-csr".to_vec(),
            ..Default::default()
        })
    };

    // The first `burst` calls pass the limiter and fail downstream on the bogus
    // token → INVALID_ARGUMENT.
    for i in 0..2 {
        let err = svc.enroll(mk()).await.unwrap_err();
        assert_eq!(
            err.code(),
            Code::InvalidArgument,
            "call {i} should reach enrollment logic, got {err:?}"
        );
    }

    // Burst spent → the next call from the same hostname is rate limited.
    let err = svc.enroll(mk()).await.unwrap_err();
    assert_eq!(
        err.code(),
        Code::ResourceExhausted,
        "burst exhausted should be rejected by the limiter, got {err:?}"
    );

    // A different hostname has its own bucket and still reaches enroll logic.
    let other = Request::new(EnrollRequest {
        enrollment_token: "nope".into(),
        hostname: format!("rl-other-{}", uuid::Uuid::new_v4()),
        csr_pem: b"x".to_vec(),
        ..Default::default()
    });
    assert_eq!(
        svc.enroll(other).await.unwrap_err().code(),
        Code::InvalidArgument,
        "an independent key must not be affected by another's limit"
    );

    std::fs::remove_dir_all(&d).ok();
}

// ── Hardening: graceful shutdown ─────────────────────────────────────────────
//
// On shutdown the gRPC server must drain an *active* stream and return promptly
// rather than hang. We boot `ingestion::serve` (insecure mode) on an ephemeral
// port, open a long-lived stream (kept active by holding the outbound sender),
// confirm it's live via the HelloAck, then cancel the shutdown token and assert
// `serve()` returns well within the grace window.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn grpc_graceful_shutdown_drains_active_stream() {
    use helm_proto::v1::agent_service_client::AgentServiceClient;
    use helm_proto::v1::{agent_message, AgentMessage, Hello};

    let p = pool().await;

    // A tenant with a known slug for the insecure-mode identity header.
    let slug = format!("gs-{}", uuid::Uuid::new_v4());
    sqlx::query(
        "INSERT INTO helm.tenants (slug, name, plan, max_devices) VALUES ($1,$1,'unlimited',1000)",
    )
    .bind(&slug)
    .execute(&p)
    .await
    .unwrap();

    // Grab a free port, then release it for the server to bind.
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };

    let d = enroll_tmp_dir();
    let mut cfg = Config::load().expect("config");
    cfg.insecure = true;
    cfg.grpc_bind = format!("127.0.0.1:{port}");
    cfg.shutdown_grace_seconds = 10;
    let state = AppState::new(
        Arc::new(cfg),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap()),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );
    let shutdown = state.shutdown.clone();

    let serve = tokio::spawn(ingestion::serve(state));
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    // Open a long-lived stream; hold `tx` so the session stays active.
    let (tx, rx) = tokio::sync::mpsc::channel::<AgentMessage>(4);
    tx.send(AgentMessage {
        payload: Some(agent_message::Payload::Hello(Hello {
            agent_version: "test".into(),
            last_metric_seq_sent: 0,
            ..Default::default()
        })),
    })
    .await
    .unwrap();

    let mut client = AgentServiceClient::connect(format!("http://127.0.0.1:{port}"))
        .await
        .expect("client connects to the insecure server");
    let mut req = tonic::Request::new(tokio_stream::wrappers::ReceiverStream::new(rx));
    req.metadata_mut()
        .insert("x-helm-tenant", slug.parse().unwrap());
    req.metadata_mut()
        .insert("x-helm-hostname", "gs-host".parse().unwrap());
    let mut inbound = client.stream(req).await.expect("stream opens").into_inner();

    // Session is live: the server answers Hello with a HelloAck.
    let first = tokio::time::timeout(std::time::Duration::from_secs(3), inbound.message())
        .await
        .expect("HelloAck should arrive promptly")
        .expect("stream ok");
    assert!(
        first.is_some(),
        "server should send a HelloAck on the active stream"
    );
    assert!(
        !serve.is_finished(),
        "server should still be up before shutdown"
    );

    // Signal shutdown. Drop the client side so the connection can close, then
    // assert serve() drains and returns inside the grace window.
    shutdown.cancel();
    drop(inbound);
    drop(client);
    drop(tx);

    let joined = tokio::time::timeout(std::time::Duration::from_secs(10), serve).await;
    joined
        .expect("serve() must return after shutdown is signalled, not hang")
        .expect("serve task should not panic")
        .expect("serve() returns Ok on graceful shutdown");

    std::fs::remove_dir_all(&d).ok();
}

// ── Observability: /metrics scrape ───────────────────────────────────────────
//
// `gather()` runs the DB-backed gauge queries against the real schema (catching
// drift in column/enum names), and the in-process ingested counter is reflected.

#[tokio::test]
#[ignore]
async fn metrics_gather_reflects_db_and_counter() {
    use helm_server::metrics;

    let p = pool().await;
    let tenant = make_tenant(&p).await;

    // An online device and a firing alert this test owns.
    let device = storage::devices::upsert_by_hostname(&p, tenant, "metrics-host", Some("0.1.0"))
        .await
        .unwrap();
    sqlx::query("UPDATE helm.devices SET status = 'online' WHERE id = $1")
        .bind(device)
        .execute(&p)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO helm.alerts (tenant_id, device_id, severity, state, title, dedup_key)
         VALUES ($1, $2, 'warn'::helm.alert_severity, 'firing', 'metrics test', $3)",
    )
    .bind(tenant)
    .bind(device)
    .bind(format!("metrics-test:{}", uuid::Uuid::new_v4()))
    .execute(&p)
    .await
    .unwrap();

    let d = enroll_tmp_dir();
    let state = AppState::new(
        Arc::new(Config::load().expect("config")),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap()),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );
    state.metrics.inc_ingested(42);
    state
        .metrics
        .observe_ingest_batch(std::time::Duration::from_millis(7));

    let snap = metrics::gather(&state)
        .await
        .expect("gather should query cleanly");

    // Aggregate counts are cross-tenant, so assert "at least ours" rather than
    // exact totals (the shared DB may hold rows from other tests).
    assert!(
        snap.devices_online >= 1,
        "our online device should be counted"
    );
    assert!(snap.devices_total >= 1);
    assert!(
        snap.alerts_firing >= 1,
        "our firing alert should be counted"
    );
    assert_eq!(snap.metrics_ingested_total, 42);

    let text = metrics::render_exposition(&snap);
    assert!(text.contains("helm_metrics_ingested_total 42"));
    assert!(text.contains("# TYPE helm_devices_online gauge"));
    assert!(text.contains("# TYPE helm_ingest_batch_duration_seconds histogram"));
    assert!(
        text.contains("helm_ingest_batch_duration_seconds_count 1"),
        "the one observed batch should be counted"
    );

    std::fs::remove_dir_all(&d).ok();
}

// ── Agent updates: binary store (ADR-0005) ───────────────────────────────────
//
// Exercises storage::agent_binaries against the real schema (migration 0016):
// upsert is keyed by (version, arch) so re-pushing replaces in place, and
// get/list read it back.

#[tokio::test]
#[ignore]
async fn agent_binaries_upsert_is_keyed_by_version_arch() {
    use helm_server::storage::agent_binaries;

    let p = pool().await;
    let version = format!("0.0.0-test-{}", uuid::Uuid::new_v4());
    let arch = "aarch64-unknown-linux-gnu";
    let sha_a = "a".repeat(64);
    let sha_b = "b".repeat(64);

    let row = agent_binaries::upsert(&p, &version, arch, &sha_a, 1234, &[1, 2, 3], None)
        .await
        .unwrap();
    assert_eq!(row.version, version);
    assert_eq!(row.size_bytes, 1234);
    assert_eq!(row.signature, vec![1, 2, 3]);

    let got = agent_binaries::get(&p, &version, arch)
        .await
        .unwrap()
        .expect("row should exist");
    assert_eq!(got.id, row.id);
    assert_eq!(got.sha256, sha_a);

    // Re-push the same (version, arch) → updates in place (same id, new bytes).
    let row2 = agent_binaries::upsert(&p, &version, arch, &sha_b, 4321, &[9], None)
        .await
        .unwrap();
    assert_eq!(
        row2.id, row.id,
        "conflict updates the existing row, not a new one"
    );
    assert_eq!(row2.sha256, sha_b);
    assert_eq!(row2.size_bytes, 4321);

    assert!(
        agent_binaries::list(&p)
            .await
            .unwrap()
            .iter()
            .any(|r| r.version == version && r.sha256 == sha_b),
        "the published binary should appear in the list"
    );

    // agent_binaries is server-global (not tenant-scoped), so clean up after
    // ourselves — otherwise every test run leaves a junk version in the picker.
    sqlx::query("DELETE FROM helm.agent_binaries WHERE version = $1")
        .bind(&version)
        .execute(&p)
        .await
        .unwrap();
}

// ── Agent updates: FetchAgentBinary streaming RPC (ADR-0005 slice 2) ──────────
//
// Boots the insecure gRPC server, publishes a multi-chunk binary on disk + in
// the DB, then downloads it over the RPC and asserts it reassembles
// byte-for-byte. Also asserts an unknown (version, arch) is NotFound.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn fetch_agent_binary_streams_the_published_bytes() {
    use helm_proto::v1::agent_service_client::AgentServiceClient;
    use helm_proto::v1::FetchAgentBinaryRequest;
    use helm_server::storage::agent_binaries;

    let p = pool().await;
    let slug = format!("ab-{}", uuid::Uuid::new_v4());
    sqlx::query(
        "INSERT INTO helm.tenants (slug, name, plan, max_devices) VALUES ($1,$1,'unlimited',1000)",
    )
    .bind(&slug)
    .execute(&p)
    .await
    .unwrap();

    // A binary larger than the 64 KiB chunk so we exercise multi-chunk streaming.
    let mut payload = Vec::with_capacity(200_000);
    for i in 0..200_000u32 {
        payload.push((i % 251) as u8);
    }
    let sha = hex::encode(Sha256::digest(&payload));
    let arch = "aarch64-unknown-linux-gnu";
    let version = format!("9.9.9-fetch-{}", uuid::Uuid::new_v4());

    let bins_dir = enroll_tmp_dir();
    std::fs::write(bins_dir.join(&sha), &payload).unwrap();

    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let d = enroll_tmp_dir();
    let mut cfg = Config::load().expect("config");
    cfg.insecure = true;
    cfg.grpc_bind = format!("127.0.0.1:{port}");
    cfg.agent_binaries_dir = bins_dir.clone();
    let state = AppState::new(
        Arc::new(cfg),
        p.clone(),
        Arc::new(Bus::new(64)),
        Arc::new(Ca::load_or_generate(&d.join("ca.crt"), &d.join("ca.key")).unwrap()),
        Arc::new(CommandSigner::load_or_generate(&d.join("cmd.key")).unwrap()),
    );
    // Record the published binary (dummy signature — the RPC verifies size+hash).
    agent_binaries::upsert(
        &p,
        &version,
        arch,
        &sha,
        payload.len() as i64,
        &[0u8; 64],
        None,
    )
    .await
    .unwrap();

    let shutdown = state.shutdown.clone();
    let serve = tokio::spawn(ingestion::serve(state));
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let mut client = AgentServiceClient::connect(format!("http://127.0.0.1:{port}"))
        .await
        .expect("client connects");

    let mk = |version: &str| {
        let mut req = tonic::Request::new(FetchAgentBinaryRequest {
            version: version.to_string(),
            arch: arch.to_string(),
        });
        req.metadata_mut()
            .insert("x-helm-tenant", slug.parse().unwrap());
        req.metadata_mut()
            .insert("x-helm-hostname", "ab-host".parse().unwrap());
        req
    };

    // Happy path: reassemble the stream and compare.
    let mut stream = client
        .fetch_agent_binary(mk(&version))
        .await
        .expect("fetch should start")
        .into_inner();
    let mut got = Vec::new();
    while let Some(chunk) = stream.message().await.expect("chunk") {
        got.extend_from_slice(&chunk.data);
    }
    assert_eq!(got.len(), payload.len(), "reassembled length matches");
    assert_eq!(got, payload, "reassembled bytes match the published binary");

    // Unknown version → NotFound.
    let err = client
        .fetch_agent_binary(mk("0.0.0-does-not-exist"))
        .await
        .expect_err("unknown binary should error");
    assert_eq!(err.code(), tonic::Code::NotFound);

    shutdown.cancel();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(10), serve).await;
    // Don't leave a junk version in the (server-global) release list.
    sqlx::query("DELETE FROM helm.agent_binaries WHERE version = $1")
        .bind(&version)
        .execute(&p)
        .await
        .ok();
    std::fs::remove_dir_all(&bins_dir).ok();
    std::fs::remove_dir_all(&d).ok();
}

// ── Liveness: offline sweep + revival ────────────────────────────────────────
//
// touch_seen keeps a streaming device online; mark_stale_offline flips a quiet
// one to offline and reports the transition so the server can publish it.

#[tokio::test]
#[ignore]
async fn liveness_sweep_marks_stale_offline_and_touch_revives() {
    use helm_server::storage::devices;

    let p = pool().await;
    let tenant = make_tenant(&p).await;
    let device = devices::upsert_by_hostname(&p, tenant, "live-host", Some("0.1.0"))
        .await
        .unwrap();

    // Force it online but last seen 10 minutes ago.
    sqlx::query(
        "UPDATE helm.devices SET status = 'online', last_seen_at = now() - interval '10 minutes' WHERE id = $1",
    )
    .bind(device)
    .execute(&p)
    .await
    .unwrap();

    // A 60s threshold should sweep it offline and report the transition.
    let transitioned = devices::mark_stale_offline(&p, 60.0).await.unwrap();
    assert!(
        transitioned
            .iter()
            .any(|(d, t)| *d == device && *t == tenant),
        "stale device should be reported as transitioned"
    );
    let status: String = sqlx::query_scalar("SELECT status::text FROM helm.devices WHERE id = $1")
        .bind(device)
        .fetch_one(&p)
        .await
        .unwrap();
    assert_eq!(status, "offline");

    // A fresh signal revives it (returns true only on the offline→online edge).
    assert!(
        devices::touch_seen(&p, device).await.unwrap(),
        "touch_seen should report the revival"
    );
    let status: String = sqlx::query_scalar("SELECT status::text FROM helm.devices WHERE id = $1")
        .bind(device)
        .fetch_one(&p)
        .await
        .unwrap();
    assert_eq!(status, "online");

    // Already online → no transition reported.
    assert!(!devices::touch_seen(&p, device).await.unwrap());

    // A fresh device is not swept (last_seen is recent).
    let again = devices::mark_stale_offline(&p, 60.0).await.unwrap();
    assert!(!again.iter().any(|(d, _)| *d == device));
}

// ── Auth: account lockout (security review) ──────────────────────────────────
//
// record_failed_login must (a) advance the counter atomically under concurrency
// — the bug was N parallel failures all writing K+1, so the lock never tripped —
// (b) lock at the threshold, and (c) forgive an expired lock instead of
// re-locking the account on the user's first post-expiry mistake.

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore]
async fn login_lockout_atomic_increment_and_recovery() {
    use helm_server::storage::users::record_failed_login;

    let p = pool().await;
    let tenant = make_tenant(&p).await;

    // (a) 10 concurrent failures must advance the counter by 10 (a read-modify-
    //     write would land on ~1). High threshold so it doesn't lock mid-race.
    let racer = make_user(&p, tenant).await;
    let mut handles = Vec::new();
    for _ in 0..10 {
        let pool = p.clone();
        handles.push(tokio::spawn(async move {
            record_failed_login(&pool, racer, 1000, 900.0)
                .await
                .unwrap();
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    let count: i32 = sqlx::query_scalar("SELECT failed_logins FROM helm.users WHERE id = $1")
        .bind(racer)
        .fetch_one(&p)
        .await
        .unwrap();
    assert_eq!(
        count, 10,
        "10 concurrent failures must advance the counter by 10"
    );

    // (b) The counter climbs, then locks exactly at the threshold.
    let user = make_user(&p, tenant).await;
    for i in 1..=4 {
        let (n, lock) = record_failed_login(&p, user, 5, 900.0).await.unwrap();
        assert_eq!(n, i);
        assert!(lock.is_none(), "must not lock before the threshold");
    }
    let (n, lock) = record_failed_login(&p, user, 5, 900.0).await.unwrap();
    assert_eq!(n, 5);
    assert!(
        lock.expect("locked at threshold") > chrono::Utc::now(),
        "lock is in the future"
    );

    // (c) Once the lock expires, the next failure restarts the count at 1 and
    //     clears the lock — the user is NOT instantly re-locked (the old bug
    //     computed 5+1 >= 5 and re-locked on a single mistake).
    sqlx::query("UPDATE helm.users SET locked_until = now() - interval '1 minute' WHERE id = $1")
        .bind(user)
        .execute(&p)
        .await
        .unwrap();
    let (n, lock) = record_failed_login(&p, user, 5, 900.0).await.unwrap();
    assert_eq!(n, 1, "expired lock is forgiven — counter restarts at 1");
    assert!(lock.is_none(), "one post-expiry mistake must not re-lock");
}
