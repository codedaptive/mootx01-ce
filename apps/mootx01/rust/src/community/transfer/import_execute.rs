//! `CommunityTransferCoordinator::import_execute`:
//! `moot_community_transfer_import_execute`. Its tests are
//! tests/integration/community_transfer/import_execute.rs and the Swift twins.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::queued_job::queued_job;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_execution_outcome::TransferExecutionOutcome;

impl CommunityTransferCoordinator {
    /// Submits the import job of a fresh plan (Swift `importExecute`): the
    /// `fresh_plan` checks, then failed{unexpected-failure} for a plan with
    /// no source, else a queued job with its source URL and
    /// submitted{jobID}. The clock is read once: the plan check, the job's
    /// created stamp and the import share that instant.
    pub fn import_execute(&self, plan_token: &str) -> Value {
        let now_ms = self.now_ms();
        let plan = match self.fresh_plan(plan_token, now_ms) {
            Ok(plan) => plan,
            Err(answer) => return answer,
        };
        let (Some(source), Some(source_url)) = (plan.source_path, plan.source_url) else {
            return TransferExecutionOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() }.to_json();
        };
        let mut job = queued_job("import", plan_token, now_ms);
        job.source_url = Some(source_url);
        let estimated = plan.estimated_transfer_count;
        self.submit_job(job, move |coordinator, job_id| coordinator.run_import_job(job_id, &source, estimated, now_ms))
    }
}
