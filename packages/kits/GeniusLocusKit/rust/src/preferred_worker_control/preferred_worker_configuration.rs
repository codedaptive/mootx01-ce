// preferred_worker_control/preferred_worker_configuration.rs — PreferredWorkerConfiguration, the locally
// accepted worker catalog and identity.

use crate::preferred_worker::{CoordinationPolicy, QualifiedWorkerProfile, WorkerResourceClass};

#[derive(Clone,serde::Serialize,serde::Deserialize)]
#[serde(rename_all="camelCase")]
pub struct PreferredWorkerConfiguration {
    pub local_device_id:String, pub language:String, pub authorized_scope_ref:String,
    pub catalog:Vec<QualifiedWorkerProfile>, pub resource_class:WorkerResourceClass,
    pub policy:CoordinationPolicy,
}
