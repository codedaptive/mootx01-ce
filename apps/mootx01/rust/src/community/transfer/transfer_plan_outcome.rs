//! `TransferPlanOutcome`: the result of an import or export plan.

use serde_json::{json, Map, Value};

use super::transfer_plan::TransferPlan;
use crate::community::contract::mcp_envelope;

/// Discriminated by `outcome` on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferPlanOutcome {
    Planned { plan: TransferPlan },
    /// The request is understood and refused by validation or policy.
    Denied { reason: String },
    /// An unexpected error.
    Failed { reason: String },
}

impl TransferPlanOutcome {
    /// The MCP envelope around the outcome.
    pub fn to_json(&self) -> Value {
        mcp_envelope(match self {
            Self::Planned { plan } => {
                Map::from_iter([("outcome".to_owned(), json!("planned")), ("plan".to_owned(), plan.to_json())])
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

#[cfg(test)] #[path = "transfer_plan_outcome_tests.rs"] mod tests;
