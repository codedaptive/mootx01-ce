//! `CommunityTransferCoordinator::fresh_plan`: the checks import and export
//! execute share, in Swift's order.
//!
//! No test file of its own: import_execute.rs, export_execute.rs and
//! job_status.rs in tests/integration/community_transfer/ and the Swift twins
//! check each answer and its order.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::estate_fingerprint::estate_fingerprint;
use super::plan_token::{extract_plan_fingerprint, extract_plan_uuid};
use super::transfer_constants::{PLAN_STALE, POLICY_REFUSED, UNEXPECTED_FAILURE};
use super::transfer_execution_outcome::TransferExecutionOutcome;
use super::transfer_plan_record::TransferPlanRecord;

impl CommunityTransferCoordinator {
    /// The plan `plan_token` names, when an execute may submit it; else the
    /// envelope the execute answers instead. In order: a job already
    /// submitted for this exact token is `submitted` with its id (the sidecar
    /// keeps it across a restart); a token with no uuid half is
    /// `failed{unexpected-failure}`; no such plan is `denied{plan-stale}`; a
    /// plan not permitted is `denied{policy-refused}`; an estate read error is
    /// `failed{unexpected-failure}`; a fingerprint half that is not the
    /// estate's at `now_ms` is `denied{plan-stale}`.
    pub(super) fn fresh_plan(&self, plan_token: &str, now_ms: i64) -> Result<TransferPlanRecord, Value> {
        let failed = || TransferExecutionOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() }.to_json();
        let denied = |reason: &str| TransferExecutionOutcome::Denied { reason: reason.to_owned() }.to_json();
        let plan_uuid = extract_plan_uuid(plan_token);
        let (submitted, plan) = self
            .with_state(|state| {
                let submitted = state.jobs.iter().find(|(_, job)| job.plan_token == plan_token).map(|(id, _)| id.clone());
                (submitted, plan_uuid.and_then(|uuid| state.plans.get(uuid).cloned()))
            })
            .ok_or_else(failed)?;
        if let Some(job_id) = submitted {
            return Err(TransferExecutionOutcome::Submitted { job_id }.to_json());
        }
        if plan_uuid.is_none() {
            return Err(failed());
        }
        let plan = plan.ok_or_else(|| denied(PLAN_STALE))?;
        if !plan.execution_permitted {
            return Err(denied(POLICY_REFUSED));
        }
        let occupied = self.estate.occupied_lineage_ids(now_ms).map_err(|_| failed())?;
        if estate_fingerprint(&occupied) != extract_plan_fingerprint(plan_token) {
            return Err(denied(PLAN_STALE));
        }
        Ok(plan)
    }
}
