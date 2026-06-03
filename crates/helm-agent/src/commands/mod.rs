//! Remote command execution. Three layers:
//!   - `allowlist` — compile-time set of accepted command kinds.
//!   - `verify`    — Ed25519 signature check against the server's public key.
//!   - `executor`  — actually runs the command and produces a CommandResult.

pub mod allowlist;
pub mod executor;
pub mod update;
pub mod verify;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CommandResult {
    pub fn ok() -> Self {
        Self {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    pub fn with_stdout(mut self, s: impl Into<String>) -> Self {
        self.stdout = truncate(s.into(), 16 * 1024);
        self
    }

    pub fn fail(exit_code: i32, stderr: impl Into<String>) -> Self {
        Self {
            exit_code,
            stdout: String::new(),
            stderr: truncate(stderr.into(), 16 * 1024),
        }
    }
}

pub(crate) fn truncate(mut s: String, max: usize) -> String {
    if s.len() > max {
        s.truncate(max);
        s.push_str("\n[truncated]");
    }
    s
}
