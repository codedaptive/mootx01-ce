//! `TransferExecutionOutcome`: the result of an import or export execute.

use serde_json::{json, Map, Value};

use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferExecutionOutcome {
    Submitted { job_id: String },
    Denied { reason: String },
    Failed { reason: String },
}

impl TransferExecutionOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Submitted { job_id } => {
                Map::from_iter([("outcome".to_owned(), json!("submitted")), ("jobID".to_owned(), json!(job_id))])
            }
            Self::Denied { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("denied")), ("reason".to_owned(), json!(reason))])
            }
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "transfer_execution_outcome_tests.rs"] mod tests;
