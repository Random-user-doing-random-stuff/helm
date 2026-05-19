//! Command issuance + lifecycle bookkeeping.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueCommand {
    pub device_id: uuid::Uuid,
    pub kind: String,
    pub payload: serde_json::Value,
    pub timeout_seconds: u32,
    pub idempotency_key: Option<String>,
}
