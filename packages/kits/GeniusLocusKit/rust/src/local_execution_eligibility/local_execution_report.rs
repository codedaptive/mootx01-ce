// local_execution_eligibility/local_execution_report.rs — the admission answer and its reason.

use super::DutyEligibility;
use serde::Serialize;

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="camelCase")]
pub struct LocalExecutionReport {pub eligibility:DutyEligibility,pub reason:&'static str,pub maximum_sources:usize}
impl LocalExecutionReport {pub fn runnable(&self)->bool {self.eligibility==DutyEligibility::Runnable}}
