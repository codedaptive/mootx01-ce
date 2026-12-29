//! `JobStatusOutcome`: the result of `moot_community_transfer_job_status`.

use serde_json::{json, Map, Value};

use super::transfer_job_state::TransferJobState;
use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire. `Status` echoes the requested job id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobStatusOutcome {
    Status { job_id: String, job_state: TransferJobState },
    NotFound,
    Failed { reason: String },
}

impl JobStatusOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Status { job_id, job_state } => Map::from_iter([
                ("outcome".to_owned(), json!("status")),
                ("jobID".to_owned(), json!(job_id)),
                ("jobState".to_owned(), job_state.to_json()),
            ]),
            Self::NotFound => Map::from_iter([("outcome".to_owned(), json!("notFound"))]),
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "job_status_outcome_tests.rs"] mod tests;
