// local_execution_eligibility/local_thermal_state.rs — the device thermal observation.

use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub enum LocalThermalState {Nominal,Fair,Serious,Critical,Unknown}
