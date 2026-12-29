// preferred_worker/worker_resource_class.rs — WorkerResourceClass, the size of device a provider
// runs on.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum WorkerResourceClass { Mobile, Desktop, Server }
