//! `LanStatus`: the result of `moot_community_lan_status`.

use serde_json::{json, Value};

use super::lan_authentication::LanAuthentication;

/// The serving state, discriminated by `state` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanStatus {
    /// Serving is off.
    Stopped,
    /// The bind is in progress.
    Starting,
    /// The socket is bound and accepting connections.
    Active { endpoint: String, authentication: LanAuthentication },
    /// The socket was lost mid-run.
    Interrupted { reason: String },
    /// Serving cannot start, as opposed to merely being stopped.
    Blocked { reason: String },
    /// An unrecoverable internal error while serving.
    Failed { reason: String },
}

impl LanStatus {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Stopped => json!({"state": "stopped"}),
            Self::Starting => json!({"state": "starting"}),
            Self::Active { endpoint, authentication } => json!({
                "state": "active",
                "endpoint": endpoint,
                "authentication": authentication.wire(),
            }),
            Self::Interrupted { reason } => json!({"state": "interrupted", "reason": reason}),
            Self::Blocked { reason } => json!({"state": "blocked", "reason": reason}),
            Self::Failed { reason } => json!({"state": "failed", "reason": reason}),
        }
    }
}

#[cfg(test)]
#[path = "lan_status_tests.rs"]
mod tests;
