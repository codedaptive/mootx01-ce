// local_execution_eligibility/duty_eligibility.rs — whether a duty may run locally now.

use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub enum DutyEligibility {Runnable,DeferredToProvider,WaitingResource,Disabled,Unavailable}
