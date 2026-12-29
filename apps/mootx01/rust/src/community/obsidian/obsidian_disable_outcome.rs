//! `ObsidianDisableOutcome`: the result of `moot_community_obsidian_disable`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// A disable's outcome, discriminated by `outcome` on the wire (Swift
/// `ObsidianDisableOutcome`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsidianDisableOutcome {
    /// The sync service stopped; the vault's content stays on disk.
    DisabledOnly,
    /// The sync service stopped and the vault's content was removed. The
    /// coordinator never removes content, so it never answers this.
    DisabledAndRemoved,
    /// The stop met an unexpected error.
    Failed { reason: String },
}

impl ObsidianDisableOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::DisabledOnly => Map::from_iter([("outcome".to_owned(), json!("disabledOnly"))]),
            Self::DisabledAndRemoved => Map::from_iter([("outcome".to_owned(), json!("disabledAndRemoved"))]),
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "obsidian_disable_outcome_tests.rs"] mod tests;
