//! Remote command executor with compile-time allow-list.

pub mod allowlist;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub async fn execute(kind: allowlist::Kind, _payload: &serde_json::Value) -> anyhow::Result<CommandResult> {
    match kind {
        allowlist::Kind::Reboot => {
            tracing::warn!("reboot requested — would invoke systemctl reboot");
            Ok(CommandResult {
                exit_code: 0,
                stdout: "scheduled".into(),
                stderr: String::new(),
            })
        }
        allowlist::Kind::ClearTmp => {
            // TODO: actual implementation
            Ok(CommandResult {
                exit_code: 0,
                stdout: "cleared".into(),
                stderr: String::new(),
            })
        }
        _ => anyhow::bail!("command kind not implemented yet"),
    }
}
