// local_execution_eligibility/local_lifecycle_state.rs — the application lifecycle observation.

use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub enum LocalLifecycleState {Foreground,Background,Inactive,Service}
