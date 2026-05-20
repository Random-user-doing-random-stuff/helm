//! Actually run the requested command. Each kind has a dedicated handler
//! so we never reach `Command::new("anything-the-server-said")` — the kind
//! enum is the only switch.

use super::{allowlist::Kind, CommandResult};
use tokio::process::Command;

pub async fn execute(kind: Kind, payload: &serde_json::Value) -> CommandResult {
    match kind {
        Kind::Reboot => reboot().await,
        Kind::Shutdown => shutdown().await,
        Kind::RestartService => restart_service(payload).await,
        Kind::ClearTmp => clear_tmp().await,
        Kind::CollectDiagnostics => collect_diagnostics().await,
        // Defer to a follow-up commit; mark as rejected so the operator sees it.
        Kind::UpdateAgent | Kind::RotateCert | Kind::RunScript => {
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
        run_shell(&format!("systemctl restart {name}")).await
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
