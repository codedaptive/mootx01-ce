// local_execution_eligibility/local_power_state.rs — the device power-source observation.

use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub enum LocalPowerState {External,Battery,Unknown}
