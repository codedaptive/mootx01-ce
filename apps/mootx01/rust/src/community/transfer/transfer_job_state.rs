//! `TransferJobState`: the state of one transfer job.

use serde_json::{json, Map, Value};

use super::cancellation_stage::CancellationStage;
use super::transfer_counts::TransferCounts;

/// Discriminated by `state` on the wire. Absent optional fields are omitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferJobState {
    Queued,
    Running { processed: Option<usize>, total: Option<usize> },
    Waiting { reason: String },
    Completed { counts: TransferCounts, receipt: String },
    Failed { reason: String, partial: Option<TransferCounts> },
    Cancelled { stage: CancellationStage },
}

impl TransferJobState {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Queued => json!({"state": "queued"}),
            Self::Running { processed, total } => {
                let mut state = Map::from_iter([("state".to_owned(), json!("running"))]);
                if let Some(processed) = processed {
                    state.insert("processed".to_owned(), json!(processed));
                }
                if let Some(total) = total {
                    state.insert("total".to_owned(), json!(total));
                }
                Value::Object(state)
            }
            Self::Waiting { reason } => json!({"state": "waiting", "reason": reason}),
            Self::Completed { counts, receipt } => {
                json!({"state": "completed", "counts": counts.to_json(), "receipt": receipt})
            }
            Self::Failed { reason, partial: None } => json!({"state": "failed", "reason": reason}),
            Self::Failed { reason, partial: Some(partial) } => {
                json!({"state": "failed", "reason": reason, "partial": partial.to_json()})
            }
            Self::Cancelled { stage } => json!({"state": "cancelled", "stage": stage.to_json()}),
        }
    }
}

#[cfg(test)] #[path = "transfer_job_state_tests.rs"] mod tests;
