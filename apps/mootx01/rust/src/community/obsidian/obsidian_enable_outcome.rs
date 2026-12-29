//! `ObsidianEnableOutcome`: the result of `moot_community_obsidian_enable`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// An enable's outcome, discriminated by `outcome` on the wire (Swift
/// `ObsidianEnableOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsidianEnableOutcome {
    /// The sync service started.
    Enabled,
    /// A precondition failed, such as a missing or revoked authorization.
    Refused { reason: String },
    /// The sync service could not start.
    Failed { reason: String },
}

impl ObsidianEnableOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Enabled => Map::from_iter([("outcome".to_owned(), json!("enabled"))]),
            Self::Refused { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("refused")), ("reason".to_owned(), json!(reason))])
            }
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "obsidian_enable_outcome_tests.rs"] mod tests;
