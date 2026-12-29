// local_execution_eligibility/local_execution_input.rs — one snapshot of the local observations.

use super::{LocalLifecycleState, LocalPowerState, LocalThermalState};
use crate::preferred_worker::WorkerResourceClass;
use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct LocalExecutionInput {pub resource_class:WorkerResourceClass,pub thermal:LocalThermalState,
    pub power:LocalPowerState,pub lifecycle:LocalLifecycleState,pub low_power_mode:bool}
