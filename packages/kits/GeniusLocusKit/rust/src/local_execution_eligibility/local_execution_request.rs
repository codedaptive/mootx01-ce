// local_execution_eligibility/local_execution_request.rs — the kind of local run being asked for.

use serde::{Deserialize, Serialize};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize,Default)]
#[serde(rename_all="camelCase")]
pub enum LocalExecutionRequest {#[default] BackgroundBatch,ForegroundSingleSource}
