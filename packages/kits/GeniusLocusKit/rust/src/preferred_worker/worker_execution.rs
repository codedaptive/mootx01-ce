// preferred_worker/worker_execution.rs — WorkerExecution, where a selection says work runs.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub enum WorkerExecution { Local, Deferred, Disabled, Unavailable, WaitingResource }
