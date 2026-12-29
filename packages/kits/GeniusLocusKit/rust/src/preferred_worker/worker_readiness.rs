// preferred_worker/worker_readiness.rs — WorkerReadiness, whether a registered provider can run.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WorkerReadiness { Ready, LazyReady, Sleeping, Unavailable }
