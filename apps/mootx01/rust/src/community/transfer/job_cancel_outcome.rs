//! `JobCancelOutcome`: the result of `moot_community_transfer_job_cancel`.

use serde_json::{json, Map, Value};

use super::cancellation_stage::CancellationStage;
use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobCancelOutcome {
    Cancelled { stage: CancellationStage },
    NotFound,
    /// The job is already completed or failed.
    AlreadyComplete,
    Failed { reason: String },
}

impl JobCancelOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Cancelled { stage } => {
                Map::from_iter([("outcome".to_owned(), json!("cancelled")), ("stage".to_owned(), stage.to_json())])
            }
            Self::NotFound => Map::from_iter([("outcome".to_owned(), json!("notFound"))]),
            Self::AlreadyComplete => Map::from_iter([("outcome".to_owned(), json!("alreadyComplete"))]),
            Self::Failed { reason } => {
                Map::from_iter([("outcome".to_owned(), json!("failed")), ("reason".to_owned(), json!(reason))])
            }
        })
    }
}

#[cfg(test)] #[path = "job_cancel_outcome_tests.rs"] mod tests;
