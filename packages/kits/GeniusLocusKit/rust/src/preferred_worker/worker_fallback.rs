// preferred_worker/worker_fallback.rs — WorkerFallback, what happens when a remote wait ends.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkerFallback { LocalAfterWait, RemainDeferred }
