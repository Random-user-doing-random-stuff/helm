//! `update_agent`: download, verify, and swap in a new agent binary, with a
//! health-confirmed rollback guard (ADR-0005).
//!
//! Flow (Linux):
//!   1. parse + validate the command payload (version, arch, sha256, size, sig)
//!   2. refuse if the binary is for another arch, or no-op if already current
//!   3. verify the manifest signature with the command-signing key
//!   4. download via `FetchAgentBinary`, re-verify size + sha256
//!   5. spawn a detached **rollback guard** (the still-running *old* binary),
//!      write an update marker, then atomically swap the binary
//!   6. ack "restarting" and exit so systemd starts the new binary
//!   7. on the next healthy connect the new agent clears the marker; if it
//!      never does, the guard restores the previous binary past the deadline
//!
//! The pure pieces (parse / decide / verify / swap / marker / rollback
//! decision) are unit-tested; the process spawn + systemctl bits are Linux-only
//! and exercised on a real device.

use super::CommandResult;
use crate::commands::verify;
use crate::config::Config;
use ed25519_dalek::VerifyingKey;
use helm_proto::v1::{agent_service_client::AgentServiceClient, FetchAgentBinaryRequest};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// This agent's own build target triple (from build.rs).
pub const TARGET: &str = env!("HELM_AGENT_TARGET");
/// This agent's own version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long the new binary has to confirm a healthy connection before the
/// guard rolls back.
const CONFIRM_SECS: i64 = 120;

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePayload {
    pub version: String,
    pub arch: String,
    pub sha256: String,
    pub size: u64,
    /// Ed25519 signature over the canonical manifest, hex-encoded.
    pub signature: String,
}

impl UpdatePayload {
    pub fn parse(v: &serde_json::Value) -> anyhow::Result<Self> {
        let p: Self = serde_json::from_value(v.clone())?;
        if p.sha256.len() != 64 || !p.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            anyhow::bail!("sha256 must be 64 hex chars");
        }
        Ok(p)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    AlreadyCurrent,
    ArchMismatch { want: String, have: String },
    Proceed,
}

/// Idempotency + safety gate before doing any work.
pub fn decide(current_version: &str, current_arch: &str, p: &UpdatePayload) -> Decision {
    if p.arch != current_arch {
        return Decision::ArchMismatch {
            want: p.arch.clone(),
            have: current_arch.to_string(),
        };
    }
    if p.version == current_version {
        return Decision::AlreadyCurrent;
    }
    Decision::Proceed
}

/// Verify the manifest signature with the command-signing key the agent already
/// trusts (delivered in HelloAck). Independent of the command signature — a
/// tampered binary or wrong-arch swap fails here even if the command was valid.
pub fn verify_manifest(key: &VerifyingKey, p: &UpdatePayload) -> bool {
    let Ok(sig) = hex::decode(&p.signature) else {
        return false;
    };
    let manifest =
        helm_core::protocol::canonical_manifest_bytes(&p.version, &p.arch, &p.sha256, p.size);
    verify::verify(key, &manifest, &sig)
}

/// Re-verify downloaded bytes against the (signed) payload.
pub fn verify_download(bytes: &[u8], p: &UpdatePayload) -> anyhow::Result<()> {
    if bytes.len() as u64 != p.size {
        anyhow::bail!("size mismatch: got {}, expected {}", bytes.len(), p.size);
    }
    let actual = hex::encode(Sha256::digest(bytes));
    if actual != p.sha256 {
        anyhow::bail!("sha256 mismatch");
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Marker {
    pub new_version: String,
    pub exe: PathBuf,
    pub prev: PathBuf,
    pub deadline_unix: i64,
}

pub fn marker_path(exe: &Path) -> PathBuf {
    exe.with_file_name(".helm-agent-update.json")
}

pub fn write_marker(path: &Path, m: &Marker) -> anyhow::Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(m)?)?;
    Ok(())
}

pub fn read_marker(path: &Path) -> Option<Marker> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Replace `exe` with `new_bytes`, backing up the current binary to `prev`.
/// Atomic over `exe`: stage a tmp file in the same dir, then rename across it.
pub fn swap_binary(exe: &Path, new_bytes: &[u8], prev: &Path) -> std::io::Result<()> {
    let tmp = exe.with_extension("new");
    std::fs::write(&tmp, new_bytes)?;
    set_executable(&tmp)?;
    std::fs::copy(exe, prev)?; // keep the known-good binary for rollback
    std::fs::rename(&tmp, exe)?;
    Ok(())
}

#[cfg(unix)]
fn set_executable(p: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(p)?.permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(p, perms)
}
#[cfg(not(unix))]
fn set_executable(_p: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Guard decision: at/after the deadline, if the marker still exists the update
/// was never confirmed → roll back. The new agent clears the marker on a
/// healthy connect (`confirm`).
pub fn should_rollback(marker_exists: bool, deadline_unix: i64, now_unix: i64) -> bool {
    marker_exists && now_unix >= deadline_unix
}

/// Called from the transport after a healthy HelloAck: if a pending marker
/// matches the running version, the update stuck — clear it so the guard
/// stands down.
pub fn confirm(running_version: &str) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let path = marker_path(&exe);
    if let Some(m) = read_marker(&path) {
        if m.new_version == running_version {
            let _ = std::fs::remove_file(&path);
            tracing::info!(
                version = running_version,
                "agent update confirmed; marker cleared"
            );
        }
    }
}

/// Outcome of an apply attempt, so the caller can ack appropriately and decide
/// whether to restart the process.
pub enum Outcome {
    /// Nothing to do (already current, or simulated on non-Linux). -> Succeeded.
    NoOp(String),
    /// Verified + swapped; the process should ack then exit to be restarted.
    Restarting(String),
    /// Refused or failed; -> Failed with this code/message.
    Failed(i32, String),
}

impl Outcome {
    pub fn into_result(self) -> (CommandResult, bool) {
        match self {
            Outcome::NoOp(msg) => (CommandResult::ok().with_stdout(msg), false),
            Outcome::Restarting(msg) => (CommandResult::ok().with_stdout(msg), true),
            Outcome::Failed(code, msg) => (CommandResult::fail(code, msg), false),
        }
    }
}

/// Download, verify, and (on Linux) swap in the new binary, arming the rollback
/// guard. Returns whether the caller should restart the process.
pub async fn apply(cfg: &Config, key: &VerifyingKey, payload: &serde_json::Value) -> Outcome {
    let p = match UpdatePayload::parse(payload) {
        Ok(p) => p,
        Err(e) => return Outcome::Failed(2, format!("bad payload: {e}")),
    };

    match decide(VERSION, TARGET, &p) {
        Decision::AlreadyCurrent => return Outcome::NoOp(format!("already on {}", p.version)),
        Decision::ArchMismatch { want, have } => {
            return Outcome::Failed(
                3,
                format!("arch mismatch: binary is {want}, agent is {have}"),
            )
        }
        Decision::Proceed => {}
    }

    if !verify_manifest(key, &p) {
        return Outcome::Failed(4, "manifest signature invalid".into());
    }

    let bytes = match fetch_binary(cfg, &p.version, &p.arch).await {
        Ok(b) => b,
        Err(e) => return Outcome::Failed(5, format!("download failed: {e}")),
    };
    if let Err(e) = verify_download(&bytes, &p) {
        return Outcome::Failed(6, format!("downloaded binary failed verification: {e}"));
    }

    if !cfg!(target_os = "linux") {
        return Outcome::NoOp(format!(
            "verified {} ({} bytes); swap simulated on non-Linux",
            p.version,
            bytes.len()
        ));
    }

    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return Outcome::Failed(7, format!("current_exe: {e}")),
    };
    let prev = exe.with_extension("prev");
    let marker = Marker {
        new_version: p.version.clone(),
        exe: exe.clone(),
        prev: prev.clone(),
        deadline_unix: chrono::Utc::now().timestamp() + CONFIRM_SECS,
    };
    let mpath = marker_path(&exe);
    if let Err(e) = write_marker(&mpath, &marker) {
        return Outcome::Failed(8, format!("write marker: {e}"));
    }
    // Spawn the guard from the CURRENT (old) binary before the swap, so it runs
    // known-good code even if the new binary can't boot.
    if let Err(e) = spawn_guard(&exe, &mpath) {
        let _ = std::fs::remove_file(&mpath);
        return Outcome::Failed(9, format!("spawn rollback guard: {e}"));
    }
    if let Err(e) = swap_binary(&exe, &bytes, &prev) {
        let _ = std::fs::remove_file(&mpath);
        return Outcome::Failed(10, format!("swap: {e}"));
    }

    Outcome::Restarting(format!("updating to {}; restarting", p.version))
}

async fn fetch_binary(cfg: &Config, version: &str, arch: &str) -> anyhow::Result<Vec<u8>> {
    use tonic::metadata::MetadataValue;

    let channel = crate::transport::build_channel(cfg).await?;
    let mut client = AgentServiceClient::new(channel);
    let mut req = tonic::Request::new(FetchAgentBinaryRequest {
        version: version.to_string(),
        arch: arch.to_string(),
    });
    if cfg.insecure {
        // Same dev identity headers the main stream uses.
        req.metadata_mut().insert(
            "x-helm-tenant",
            MetadataValue::try_from(cfg.tenant.as_str())?,
        );
        req.metadata_mut().insert(
            "x-helm-hostname",
            MetadataValue::try_from(cfg.hostname.as_deref().unwrap_or("unknown-host"))?,
        );
    }

    let mut stream = client.fetch_agent_binary(req).await?.into_inner();
    let mut out = Vec::new();
    while let Some(chunk) = stream.message().await? {
        out.extend_from_slice(&chunk.data);
    }
    Ok(out)
}

/// Re-launch this (old) binary detached as `helm-agent rollback-guard`, so it
/// outlives the systemd restart and can restore the previous binary if the new
/// one never confirms.
#[cfg(unix)]
fn spawn_guard(exe: &Path, marker: &Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("rollback-guard").arg("--marker").arg(marker);
    // setsid → new session so it survives the parent (this agent) exiting.
    // SAFETY: `setsid()` is async-signal-safe and may be called between fork
    // and exec. The hook runs in the child process after fork, so there is no
    // shared-state risk. No allocations are performed here.
    unsafe {
        cmd.pre_exec(|| {
            // Detach from the controlling terminal / parent session.
            if libc_setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    Ok(())
}

#[cfg(not(unix))]
fn spawn_guard(_exe: &Path, _marker: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn libc_setsid() -> i64 {
    // Avoid a libc dependency for one call.
    extern "C" {
        fn setsid() -> i32;
    }
    // SAFETY: `setsid()` is an async-signal-safe POSIX function with no
    // preconditions beyond running in a process with standard libc.
    unsafe { setsid() as i64 }
}

/// The `rollback-guard` subcommand entry point. Waits until the marker's
/// deadline; if the marker is still there (update unconfirmed), restores the
/// previous binary and restarts the service.
pub async fn run_guard(marker: &Path) -> anyhow::Result<()> {
    let Some(m) = read_marker(marker) else {
        // Already confirmed (marker gone) before we even started — nothing to do.
        return Ok(());
    };
    let now = chrono::Utc::now().timestamp();
    let wait = (m.deadline_unix - now).max(0) as u64;
    tracing::info!(seconds = wait, "rollback guard armed");
    tokio::time::sleep(std::time::Duration::from_secs(wait)).await;

    if !should_rollback(
        marker.exists(),
        m.deadline_unix,
        chrono::Utc::now().timestamp(),
    ) {
        tracing::info!("update confirmed in time; guard standing down");
        return Ok(());
    }

    tracing::warn!(version = %m.new_version, "update not confirmed — rolling back");
    if m.prev.exists() {
        std::fs::copy(&m.prev, &m.exe)?;
    }
    let _ = std::fs::remove_file(marker);
    restart_service();
    Ok(())
}

#[cfg(target_os = "linux")]
fn restart_service() {
    let _ = std::process::Command::new("systemctl")
        .args(["restart", "helm-agent"])
        .status();
}
#[cfg(not(target_os = "linux"))]
fn restart_service() {}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn payload(version: &str, arch: &str, sha: &str, size: u64, sig: &str) -> UpdatePayload {
        UpdatePayload {
            version: version.into(),
            arch: arch.into(),
            sha256: sha.into(),
            size,
            signature: sig.into(),
        }
    }

    #[test]
    fn parse_rejects_bad_sha() {
        let v = serde_json::json!({
            "version":"0.2.0","arch":"x","sha256":"nothex","size":1,"signature":"00"
        });
        assert!(UpdatePayload::parse(&v).is_err());
    }

    #[test]
    fn decide_arch_then_version() {
        let p = payload("0.2.0", "other-arch", &"a".repeat(64), 1, "00");
        assert!(matches!(
            decide("0.1.0", "my-arch", &p),
            Decision::ArchMismatch { .. }
        ));

        let same = payload("0.1.0", "my-arch", &"a".repeat(64), 1, "00");
        assert_eq!(decide("0.1.0", "my-arch", &same), Decision::AlreadyCurrent);

        let go = payload("0.2.0", "my-arch", &"a".repeat(64), 1, "00");
        assert_eq!(decide("0.1.0", "my-arch", &go), Decision::Proceed);
    }

    #[test]
    fn manifest_signature_roundtrips() {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let sha = "c".repeat(64);
        let manifest = helm_core::protocol::canonical_manifest_bytes("0.2.0", "arch", &sha, 4096);
        let sig = hex::encode(sk.sign(&manifest).to_bytes());
        let p = payload("0.2.0", "arch", &sha, 4096, &sig);
        assert!(verify_manifest(&sk.verifying_key(), &p));

        // Any field change breaks it.
        let tampered = payload("0.2.1", "arch", &sha, 4096, &sig);
        assert!(!verify_manifest(&sk.verifying_key(), &tampered));
        // Garbage signature doesn't panic.
        let bad = payload("0.2.0", "arch", &sha, 4096, "zz");
        assert!(!verify_manifest(&sk.verifying_key(), &bad));
    }

    #[test]
    fn verify_download_checks_size_and_hash() {
        let bytes = b"hello world";
        let sha = hex::encode(Sha256::digest(bytes));
        let ok = payload("0.2.0", "a", &sha, bytes.len() as u64, "00");
        assert!(verify_download(bytes, &ok).is_ok());

        let wrong_size = payload("0.2.0", "a", &sha, 999, "00");
        assert!(verify_download(bytes, &wrong_size).is_err());

        let wrong_hash = payload("0.2.0", "a", &"d".repeat(64), bytes.len() as u64, "00");
        assert!(verify_download(bytes, &wrong_hash).is_err());
    }

    #[test]
    fn swap_backs_up_and_replaces() {
        let dir = std::env::temp_dir().join(format!("helm-swap-{}", uuid_like()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("helm-agent");
        std::fs::write(&exe, b"OLD").unwrap();
        let prev = exe.with_extension("prev");

        swap_binary(&exe, b"NEW-BINARY", &prev).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"NEW-BINARY");
        assert_eq!(std::fs::read(&prev).unwrap(), b"OLD");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn marker_roundtrips() {
        let dir = std::env::temp_dir().join(format!("helm-marker-{}", uuid_like()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("helm-agent");
        let m = Marker {
            new_version: "0.2.0".into(),
            exe: exe.clone(),
            prev: exe.with_extension("prev"),
            deadline_unix: 123,
        };
        let path = marker_path(&exe);
        write_marker(&path, &m).unwrap();
        assert_eq!(read_marker(&path), Some(m));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rollback_decision() {
        // Before deadline → no rollback even if marker present.
        assert!(!should_rollback(true, 100, 50));
        // At/after deadline with marker → rollback.
        assert!(should_rollback(true, 100, 100));
        assert!(should_rollback(true, 100, 150));
        // Marker cleared (confirmed) → never roll back.
        assert!(!should_rollback(false, 100, 150));
    }

    fn uuid_like() -> String {
        let mut b = [0u8; 8];
        getrandom_fill(&mut b);
        hex::encode(b)
    }
    fn getrandom_fill(b: &mut [u8]) {
        // Cheap unique-ish suffix for temp dirs; not security-sensitive.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        for (i, x) in b.iter_mut().enumerate() {
            *x = (nanos >> (i * 8)) as u8;
        }
    }
}
