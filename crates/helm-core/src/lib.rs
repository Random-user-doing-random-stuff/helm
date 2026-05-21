//! Shared types and utilities for Helm agent, server, and CLI.

pub mod error;
pub mod ids;
pub mod protocol;
pub mod telemetry;

pub use error::{Error, Result};
pub use ids::{CommandId, DeviceId, TenantId, UserId};
