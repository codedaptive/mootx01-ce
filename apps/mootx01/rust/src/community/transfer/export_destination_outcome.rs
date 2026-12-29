//! `ExportDestinationOutcome`: the result of
//! `moot_community_transfer_export_destination`.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportDestinationOutcome {
    Selected,
    Denied { reason: String },
}

impl ExportDestinationOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Selected => Map::from_iter([("outcome".to_owned(), json!("selected"))]),
            Self::Denied { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("denied")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "export_destination_outcome_tests.rs"] mod tests;
