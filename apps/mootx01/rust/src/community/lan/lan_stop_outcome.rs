//! `LanStopOutcome`: the result of `moot_community_lan_stop`.

use serde_json::{json, Value};

/// A stop's outcome, discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanStopOutcome {
    /// The socket is closed and the endpoint no longer serves.
    Stopped,
    /// The stop met an unexpected error.
    Failed { reason: String },
}

impl LanStopOutcome {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Stopped => json!({"outcome": "stopped"}),
            Self::Failed { reason } => json!({"outcome": "failed", "reason": reason}),
        }
    }
}

#[cfg(test)]
#[path = "lan_stop_outcome_tests.rs"]
mod tests;
