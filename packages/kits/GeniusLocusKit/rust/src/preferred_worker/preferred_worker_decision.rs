// preferred_worker/preferred_worker_decision.rs — PreferredWorkerDecision, the outcome of a
// producer selection.

use super::WorkerExecution;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all="camelCase")]
pub struct PreferredWorkerDecision {
    pub execution: WorkerExecution, pub selected_device_id: Option<String>,
    pub registration_id: Option<String>, pub reason: &'static str,
    pub reconsider_at: Option<i64>,
}
impl PreferredWorkerDecision {
    pub fn owed(&self) -> bool { self.execution != WorkerExecution::Disabled }
}
