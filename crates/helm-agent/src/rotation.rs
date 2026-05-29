//! Certificate rotation: keep the device's client cert fresh.
//!
//! mTLS *enforces* device certs, so an expired cert means a locked-out device
//! with no way back short of re-enrolment. The supervisor runs [`run`] as a
//! background task: it periodically reads the on-disk cert, and once it is
//! within [`ROTATION_WINDOW`] of expiry it generates a fresh keypair + CSR and
//! calls the server's `RotateCert` RPC over the *current* (still-valid) mTLS
//! channel, then atomically installs the new cert/key on disk.
//!
//! Insecure/header mode has no client cert, so the supervisor never starts
//! this task there.

use crate::config::Config;
use crate::transport;
use helm_proto::v1::{agent_service_client::AgentServiceClient, RotateCertRequest};
use rcgen::{CertificateParams, KeyPair};
use std::path::Path;
use std::time::Duration;

/// Rotate once the cert has this little life left ("7 days before expiry").
const ROTATION_WINDOW: Duration = Duration::from_secs(7 * 24 * 3600);
/// How often to check. One file parse — cheap — so a 6h cadence still gives
/// ~28 attempts inside the 7-day window for a device that's only intermittently
/// online or whose server is briefly unreachable.
const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 3600);

/// Background loop. Never returns: logs and retries on every error so a
/// transient failure (server down at check time) doesn't stop later attempts.
pub async fn run(cfg: Config) {
    let mut ticker = tokio::time::interval(CHECK_INTERVAL);
    loop {
        ticker.tick().await;
        match check_and_rotate(&cfg).await {
            Ok(true) => tracing::info!("certificate rotated"),
            Ok(false) => {}
            Err(e) => tracing::warn!(error = %e, "cert rotation check failed; will retry"),
        }
    }
}

/// Returns `Ok(true)` if a rotation happened this tick.
async fn check_and_rotate(cfg: &Config) -> anyhow::Result<bool> {
    let cert = std::fs::read(&cfg.cert_path)
        .map_err(|e| anyhow::anyhow!("read {}: {e}", cfg.cert_path.display()))?;
    let not_after = cert_not_after(&cert)?;
    let now = chrono::Utc::now().timestamp();
    if !should_rotate(not_after, now, ROTATION_WINDOW.as_secs() as i64) {
        tracing::debug!(
            days_until_expiry = (not_after - now) / 86_400,
            "cert still fresh; no rotation"
        );
        return Ok(false);
    }
    tracing::info!("cert within rotation window; rotating");
    rotate_now(cfg).await?;
    Ok(true)
}

/// Pure decision: rotate when within `window_secs` of `not_after` (or past it).
pub fn should_rotate(not_after_unix: i64, now_unix: i64, window_secs: i64) -> bool {
    now_unix + window_secs >= not_after_unix
}

/// Parse the `notAfter` (expiry) of a PEM cert as a unix timestamp.
pub fn cert_not_after(cert_pem: &[u8]) -> anyhow::Result<i64> {
    let (_, pem) = x509_parser::pem::parse_x509_pem(cert_pem)
        .map_err(|e| anyhow::anyhow!("parse pem: {e}"))?;
    let cert = pem
        .parse_x509()
        .map_err(|e| anyhow::anyhow!("parse x509: {e}"))?;
    Ok(cert.validity().not_after.timestamp())
}

/// Generate a fresh keypair + CSR, call `RotateCert` over the current mTLS
/// channel, and atomically install the returned cert/key/CA on disk.
pub async fn rotate_now(cfg: &Config) -> anyhow::Result<()> {
    let hostname = cfg
        .hostname
        .clone()
        .unwrap_or_else(|| "unknown-host".into());

    // Fresh key — rotation never reuses the old private key.
    let key = KeyPair::generate()?;
    let params = CertificateParams::new(vec![hostname])?;
    let csr = params.serialize_request(&key)?;

    // Connect with the CURRENT cert (still valid); the server identifies us by
    // its fingerprint, signs the new CSR, and rebinds the device atomically.
    let channel = transport::build_channel(cfg).await?;
    let mut client = AgentServiceClient::new(channel);
    let resp = client
        .rotate_cert(RotateCertRequest {
            csr_pem: csr.pem()?.into_bytes(),
            agent_version: env!("CARGO_PKG_VERSION").into(),
        })
        .await?
        .into_inner();

    // The server has already rebound to the NEW fingerprint, so the old cert no
    // longer identifies us on a fresh handshake — the new pair must land on
    // disk. Write the key first, then the cert that matches it, then the CA.
    // Each write is atomic (tmp + rename); a crash in the two-syscall gap
    // between renames leaves a mismatched pair (recover by re-enrolling).
    write_atomic(&cfg.key_path, key.serialize_pem().as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&cfg.key_path, std::fs::Permissions::from_mode(0o600));
    }
    write_atomic(&cfg.cert_path, &resp.cert_pem)?;
    if !resp.ca_bundle_pem.is_empty() {
        write_atomic(&cfg.ca_bundle_path, &resp.ca_bundle_pem)?;
    }

    tracing::info!(
        valid_for_seconds = resp.valid_for_seconds,
        "new cert installed (takes effect on next reconnect)"
    );
    Ok(())
}

/// Write `bytes` to `path` atomically: write a sibling temp file, fsync it,
/// then rename over the destination. `rename` replaces an existing file on both
/// unix and Windows, so readers never observe a partial write.
fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Append ".tmp" to the *full* name (not `with_extension`, which would
    // collapse agent.key and agent.crt onto the same agent.tmp).
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);

    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_rotate_triggers_inside_window_only() {
        let now = 1_000_000_000i64;
        let window = 7 * 24 * 3600;
        assert!(
            !should_rotate(now + 30 * 86_400, now, window),
            "30d out: no"
        );
        assert!(should_rotate(now + 7 * 86_400, now, window), "7d: boundary");
        assert!(should_rotate(now + 3 * 86_400, now, window), "3d out: yes");
        assert!(should_rotate(now - 86_400, now, window), "expired: yes");
    }

    #[test]
    fn cert_not_after_parses_generated_cert() {
        use time::{Duration, OffsetDateTime};

        let expected = OffsetDateTime::now_utc() + Duration::days(30);
        let mut params = CertificateParams::new(vec!["t".into()]).unwrap();
        params.not_after = expected;
        let key = KeyPair::generate().unwrap();
        let pem = params.self_signed(&key).unwrap().pem();

        let parsed = cert_not_after(pem.as_bytes()).unwrap();
        // ASN.1 GeneralizedTime is whole-second precision.
        assert!((parsed - expected.unix_timestamp()).abs() <= 2);
    }

    #[test]
    fn cert_not_after_rejects_garbage() {
        assert!(cert_not_after(b"not a pem").is_err());
    }

    #[test]
    fn write_atomic_replaces_existing() {
        let dir = std::env::temp_dir().join(format!("helm-rot-{}", uuid::Uuid::new_v4()));
        let p = dir.join("f.pem");
        write_atomic(&p, b"first").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"first");
        write_atomic(&p, b"second").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"second");
        std::fs::remove_dir_all(&dir).ok();
    }
}
