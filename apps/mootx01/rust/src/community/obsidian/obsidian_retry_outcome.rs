//! `ObsidianRetryOutcome`: the result of `moot_community_obsidian_retry`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// A retry's outcome, discriminated by `outcome` on the wire (Swift
/// `ObsidianRetryOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsidianRetryOutcome {
    /// The sync service restarted after a retryable interruption.
    Restarted,
    /// The sync is not in a retryable interruption.
    Refused { reason: String },
    /// The sync service could not restart.
    Failed { reason: String },
}

impl ObsidianRetryOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Restarted => Map::from_iter([("outcome".to_owned(), json!("restarted"))]),
            Self::Refused { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("refused")), ("reason".to_owned(), json!(reason))])
            }
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "obsidian_retry_outcome_tests.rs"] mod tests;
