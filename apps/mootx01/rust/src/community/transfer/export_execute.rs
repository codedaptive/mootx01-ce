//! `CommunityTransferCoordinator::export_execute`:
//! `moot_community_transfer_export_execute`. Its tests are export_execute.rs
//! and job_status.rs in tests/integration/community_transfer/, and the Swift
//! twins.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::queued_job::queued_job;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_execution_outcome::TransferExecutionOutcome;

impl CommunityTransferCoordinator {
    /// Submits the export job of a fresh plan (Swift `exportExecute`): the
    /// `fresh_plan` checks, then failed{unexpected-failure} for a plan with
    /// no directory, file name or scope, else a queued job with its
    /// destination and submitted{jobID}. It never answers
    /// denied{permission-revoked}: Swift documents that answer but its code
    /// never gives it. The clock is read once: the plan check, the job's
    /// created stamp and the export share that instant.
    pub fn export_execute(&self, plan_token: &str) -> Value {
        let now_ms = self.now_ms();
        let plan = match self.fresh_plan(plan_token, now_ms) {
            Ok(plan) => plan,
            Err(answer) => return answer,
        };
        let (Some(dir), Some(dir_url), Some(file_name), Some(scope_token)) =
            (plan.dest_dir, plan.dest_url, plan.dest_file_name, plan.scope_token)
        else {
            return TransferExecutionOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() }.to_json();
        };
        let mut job = queued_job("export", plan_token, now_ms);
        job.dest_url = Some(dir_url);
        job.dest_file_name = Some(file_name.clone());
        job.scope_token = Some(scope_token.clone());
        self.submit_job(job, move |coordinator, job_id| {
            coordinator.run_export_job(job_id, &dir, &file_name, &scope_token, now_ms)
        })
    }
}
