//! `SourceSelectionOutcome`: the result of `moot_community_transfer_import_source`.

use serde_json::{json, Map, Value};

use super::transfer_format::TransferFormat;
use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceSelectionOutcome {
    Selected { format: TransferFormat },
    Denied { reason: String },
}

impl SourceSelectionOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Selected { format } => {
                Map::from_iter([("outcome".to_owned(), json!("selected")), ("format".to_owned(), format.to_json())])
            }
            Self::Denied { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("denied")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "source_selection_outcome_tests.rs"] mod tests;
