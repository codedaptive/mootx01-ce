// preferred_worker/device_execution_preference.rs — DeviceExecutionPreference, one device's run
// policy for a task.

use super::{DeviceExecutionMode, WorkerFallback, WorkerResourceClass};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceExecutionPreference {
    pub device_id: String, pub task_id: String, pub mode: DeviceExecutionMode,
    pub local_budget: WorkerResourceClass, pub remote_wait_millis: i64,
    pub fallback: WorkerFallback,
}
impl DeviceExecutionPreference {
    pub fn automatic(device_id: impl Into<String>, task_id: impl Into<String>,
        budget: WorkerResourceClass) -> Self {
        Self { device_id: device_id.into(), task_id: task_id.into(), mode: DeviceExecutionMode::Auto,
            local_budget: budget, remote_wait_millis: 86_400_000,
            fallback: WorkerFallback::LocalAfterWait }
    }
}
