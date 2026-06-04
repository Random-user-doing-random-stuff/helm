//! Actually run the requested command. Each kind has a dedicated handler
//! so we never reach `Command::new("anything-the-server-said")` — the kind
//! enum is the only switch.

use super::{allowlist::Kind, CommandResult};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

pub async fn execute(kind: Kind, payload: &serde_json::Value, scripts_dir: &Path) -> CommandResult {
    match kind {
        Kind::Reboot => reboot().await,
        Kind::Shutdown => shutdown().await,
        Kind::RestartService => restart_service(payload).await,
        Kind::ClearTmp => clear_tmp().await,
        Kind::RunScript => run_script(payload, scripts_dir).await,
        Kind::CollectDiagnostics => collect_diagnostics().await,
        // update_agent + the command-triggered rotate_cert path are follow-ups;
        // autonomous cert rotation already runs in `rotation.rs`.
        Kind::UpdateAgent | Kind::RotateCert => {
            CommandResult::fail(64, format!("{kind:?} not yet implemented"))
        }
    }
}

async fn reboot() -> CommandResult {
    if cfg!(target_os = "linux") {
        run_shell("systemctl reboot --no-block || /sbin/reboot").await
    } else {
        CommandResult::ok().with_stdout("simulated reboot (non-Linux build)")
    }
}

async fn shutdown() -> CommandResult {
    if cfg!(target_os = "linux") {
        run_shell("systemctl poweroff --no-block || /sbin/poweroff").await
    } else {
        CommandResult::ok().with_stdout("simulated shutdown (non-Linux build)")
    }
}

async fn restart_service(payload: &serde_json::Value) -> CommandResult {
    let Some(name) = payload.get("service").and_then(|v| v.as_str()) else {
        return CommandResult::fail(2, "payload.service required");
    };
    // Sanity: service name is alphanumeric + . - _ @ only.
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@'))
    {
        return CommandResult::fail(2, format!("invalid service name: {name}"));
    }
    if cfg!(target_os = "linux") {
        // `--` ends option parsing so a name like `--user`/`--help` (which
        // passes the validator) is treated as a unit name, not a systemctl flag.
        // (Shell-free spawning alone doesn't stop argv-level flag parsing.)
        match Command::new("systemctl")
            .args(["restart", "--", name])
            .output()
            .await
        {
            Ok(o) => {
                let exit = o.status.code().unwrap_or(-1);
                if exit == 0 {
                    CommandResult::ok()
                } else {
                    CommandResult::fail(exit, String::from_utf8_lossy(&o.stderr).into_owned())
                }
            }
            Err(e) => CommandResult::fail(-1, format!("spawn failed: {e}")),
        }
    } else {
        CommandResult::ok().with_stdout(format!("simulated restart of {name}"))
    }
}

async fn clear_tmp() -> CommandResult {
    if cfg!(target_os = "linux") {
        // Conservative: only files older than 1 day, and never /tmp itself.
        run_shell("find /tmp -mindepth 1 -mtime +0 -delete 2>/dev/null; echo done").await
    } else {
        CommandResult::ok().with_stdout("simulated clear_tmp (non-Linux build)")
    }
}

async fn collect_diagnostics() -> CommandResult {
    let uptime = run_shell("uptime || ver").await;
    let mut text = String::new();
    text.push_str("# uptime\n");
    text.push_str(&uptime.stdout);
    CommandResult::ok().with_stdout(text)
}

async fn run_shell(cmd: &str) -> CommandResult {
    let output = if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", cmd]).output().await
    } else {
        Command::new("sh").args(["-c", cmd]).output().await
    };
    match output {
        Ok(o) => {
            let exit = o.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
            if exit == 0 {
                CommandResult::ok().with_stdout(stdout)
            } else {
                let mut r = CommandResult::fail(exit, stderr);
                r.stdout = super::truncate(stdout, 16 * 1024);
                r
            }
        }
        Err(e) => CommandResult::fail(-1, format!("spawn failed: {e}")),
    }
}

/// Interpreters the agent will run scripts under. Mirrors the server's
/// `ALLOWED_INTERPRETERS` so a script approved in the UI can actually run.
const ALLOWED_INTERPRETERS: &[&str] = &["/bin/sh", "/bin/bash", "/usr/bin/python3"];

/// `run_script`: the command carries a SHA-256 (`script_hash`), never code.
/// The agent runs the file in `scripts_dir` whose contents hash to it — a
/// disk-side allow-list. The interpreter must be allow-listed and args are
/// passed as argv (no shell, no interpolation); the server never names a path,
/// so there is no traversal surface.
///
/// Payload: `{ "script_hash": <64-hex>, "interpreter"?: str, "args"?: [str],
/// "timeout_seconds"?: u64 }`.
async fn run_script(payload: &serde_json::Value, scripts_dir: &Path) -> CommandResult {
    let plan = match plan_run_script(payload, scripts_dir) {
        Ok(p) => p,
        Err(reason) => return CommandResult::fail(2, reason),
    };

    // Spawn (not `.output()`) with kill_on_drop so that when the timeout future
    // is dropped, the child is SIGKILLed — otherwise a runaway script keeps
    // running on the Pi even after the server marks the command failed.
    let child = Command::new(&plan.interpreter)
        .arg(&plan.script)
        .args(&plan.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn();
    let child = match child {
        Ok(c) => c,
        Err(e) => return CommandResult::fail(-1, format!("spawn failed: {e}")),
    };

    match tokio::time::timeout(plan.timeout, child.wait_with_output()).await {
        Ok(Ok(o)) => {
            let exit = o.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
            let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
            if exit == 0 {
                CommandResult::ok().with_stdout(stdout)
            } else {
                let mut r = CommandResult::fail(exit, stderr);
                r.stdout = super::truncate(stdout, 16 * 1024);
                r
            }
        }
        Ok(Err(e)) => CommandResult::fail(-1, format!("wait failed: {e}")),
        // Exit 124 mirrors GNU `timeout`. The child is killed via kill_on_drop
        // as this branch drops the wait_with_output future.
        Err(_elapsed) => CommandResult::fail(
            124,
            format!("script timed out after {}s", plan.timeout.as_secs()),
        ),
    }
}

struct ScriptPlan {
    interpreter: String,
    script: PathBuf,
    args: Vec<String>,
    timeout: Duration,
}

/// Pure planning step (parse + validate + resolve), split out so it's
/// unit-testable without spawning a process (the executor only runs on Linux).
fn plan_run_script(payload: &serde_json::Value, scripts_dir: &Path) -> Result<ScriptPlan, String> {
    let hash = payload
        .get("script_hash")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("run_script requires a 64-char SHA-256 'script_hash'".into());
    }

    let interpreter = payload
        .get("interpreter")
        .and_then(|v| v.as_str())
        .unwrap_or("/bin/sh");
    if !ALLOWED_INTERPRETERS.contains(&interpreter) {
        return Err(format!("interpreter not allowed: {interpreter}"));
    }

    let args: Vec<String> = payload
        .get("args")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    // Clamp to [1, 3600]s (matches the server's script validation); default 60.
    let timeout = Duration::from_secs(
        payload
            .get("timeout_seconds")
            .and_then(|v| v.as_u64())
            .unwrap_or(60)
            .clamp(1, 3600),
    );

    let script = find_script_by_hash(scripts_dir, &hash)
        .map_err(|e| format!("scanning {}: {e}", scripts_dir.display()))?
        .ok_or_else(|| {
            format!(
                "no approved script in {} matches hash {hash}",
                scripts_dir.display()
            )
        })?;

    Ok(ScriptPlan {
        interpreter: interpreter.to_string(),
        script,
        args,
        timeout,
    })
}

/// Find a regular file directly under `dir` whose SHA-256 (lowercase hex)
/// equals `want_hex`. Only the directory is scanned; a missing dir is no match.
fn find_script_by_hash(dir: &Path, want_hex: &str) -> std::io::Result<Option<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if hex::encode(digest) == want_hex {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_scripts() -> PathBuf {
        let d = std::env::temp_dir().join(format!("helm-scripts-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    #[test]
    fn plans_a_matching_script_with_args() {
        let dir = tmp_scripts();
        let body = b"#!/bin/sh\necho hi\n";
        std::fs::write(dir.join("hello.sh"), body).unwrap();

        let payload = serde_json::json!({
            "script_hash": sha256_hex(body),
            "interpreter": "/bin/bash",
            "args": ["--flag", "x"],
            "timeout_seconds": 5,
        });
        let plan = plan_run_script(&payload, &dir).expect("should plan");
        assert_eq!(plan.interpreter, "/bin/bash");
        assert!(plan.script.ends_with("hello.sh"));
        assert_eq!(plan.args, vec!["--flag", "x"]);
        assert_eq!(plan.timeout, Duration::from_secs(5));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn defaults_interpreter_and_timeout() {
        let dir = tmp_scripts();
        let body = b"echo default";
        std::fs::write(dir.join("d.sh"), body).unwrap();
        let plan = plan_run_script(
            &serde_json::json!({ "script_hash": sha256_hex(body) }),
            &dir,
        )
        .unwrap();
        assert_eq!(plan.interpreter, "/bin/sh");
        assert_eq!(plan.timeout, Duration::from_secs(60));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn timeout_is_clamped() {
        let dir = tmp_scripts();
        let body = b"echo clamp";
        std::fs::write(dir.join("c.sh"), body).unwrap();
        let h = sha256_hex(body);
        let too_big = plan_run_script(
            &serde_json::json!({ "script_hash": h, "timeout_seconds": 99_999 }),
            &dir,
        )
        .unwrap();
        assert_eq!(too_big.timeout, Duration::from_secs(3600), "clamped to max");
        let zero = plan_run_script(
            &serde_json::json!({ "script_hash": h, "timeout_seconds": 0 }),
            &dir,
        )
        .unwrap();
        assert_eq!(zero.timeout, Duration::from_secs(1), "clamped to min");
        std::fs::remove_dir_all(&dir).ok();
    }

    // Behavioural: actually spawn a sleeping script and prove the timeout fires
    // (exit 124) well before the script's own sleep. Unix-only — the executor
    // needs /bin/sh; skipped on the Windows dev box, runs on the Pi + CI.
    #[cfg(unix)]
    #[tokio::test]
    async fn run_script_kills_on_timeout() {
        let dir = tmp_scripts();
        let body = b"#!/bin/sh\nsleep 30\n";
        std::fs::write(dir.join("slow.sh"), body).unwrap();
        let payload = serde_json::json!({
            "script_hash": sha256_hex(body),
            "timeout_seconds": 1,
        });
        let started = std::time::Instant::now();
        let result = run_script(&payload, &dir).await;
        assert_eq!(result.exit_code, 124, "timed-out script reports exit 124");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "must return at the timeout, not wait out the 30s sleep"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rejects_hash_with_no_matching_file() {
        let dir = tmp_scripts();
        std::fs::write(dir.join("a.sh"), b"echo a").unwrap();
        assert!(
            plan_run_script(&serde_json::json!({ "script_hash": "0".repeat(64) }), &dir).is_err()
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rejects_malformed_hash() {
        let dir = tmp_scripts();
        for bad in ["", "abc", &"g".repeat(64)] {
            assert!(
                plan_run_script(&serde_json::json!({ "script_hash": bad }), &dir).is_err(),
                "bad hash: {bad}"
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rejects_disallowed_interpreter_even_with_a_match() {
        let dir = tmp_scripts();
        let body = b"echo x";
        std::fs::write(dir.join("s.sh"), body).unwrap();
        let payload = serde_json::json!({
            "script_hash": sha256_hex(body),
            "interpreter": "/usr/bin/perl",
        });
        assert!(plan_run_script(&payload, &dir).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_scripts_dir_is_a_clean_no_match() {
        let dir = std::env::temp_dir().join(format!("helm-absent-{}", uuid::Uuid::new_v4()));
        assert!(find_script_by_hash(&dir, &"a".repeat(64))
            .unwrap()
            .is_none());
        assert!(
            plan_run_script(&serde_json::json!({ "script_hash": "a".repeat(64) }), &dir).is_err()
        );
    }
}
