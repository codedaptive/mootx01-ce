//! `LanStartOutcome`: the result of `moot_community_lan_start`.

use serde_json::{json, Value};

use super::lan_authentication::LanAuthentication;

/// A start's outcome, discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanStartOutcome {
    /// The socket is bound, the token minted and serving active.
    Started { endpoint: String, authentication: LanAuthentication },
    /// Refused before binding.
    Denied { reason: String },
    /// An unexpected error during the bind or the token mint.
    Failed { reason: String },
}

impl LanStartOutcome {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Started { endpoint, authentication } => json!({
                "outcome": "started",
                "endpoint": endpoint,
                "authentication": authentication.wire(),
            }),
            Self::Denied { reason } => json!({"outcome": "denied", "reason": reason}),
            Self::Failed { reason } => json!({"outcome": "failed", "reason": reason}),
        }
    }
}

#[cfg(test)]
#[path = "lan_start_outcome_tests.rs"]
mod tests;
