//! `CommunityTransferCoordinator::submit_job`: queues a job and hands its
//! body to the runner.
//!
//! No test file of its own: import_execute.rs and export_execute.rs in
//! tests/integration/community_transfer/ check the queued record and that the
//! body runs.

use serde_json::Value;
use uuid::Uuid;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::persisted_job::PersistedJob;
use super::save_jobs::save_jobs;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_execution_outcome::TransferExecutionOutcome;

impl CommunityTransferCoordinator {
    /// Records `job` under a new lowercase v4 job id with no cancel request,
    /// saves the sidecar, releases the lock, then hands `body` (given a clone
    /// of this coordinator and the job id) to the runner. Answers
    /// `submitted{jobID}`, or `failed{unexpected-failure}` when the lock is
    /// poisoned.
    pub(super) fn submit_job(&self, job: PersistedJob, body: impl FnOnce(&Self, &str) + Send + 'static) -> Value {
        let job_id = Uuid::new_v4().to_string();
        let recorded = self.with_state(|state| {
            state.jobs.insert(job_id.clone(), job);
            state.cancel_requested.remove(&job_id);
            save_jobs(&self.layout_dir, &state.jobs);
        });
        if recorded.is_none() {
            return TransferExecutionOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() }.to_json();
        }
        let coordinator = self.clone();
        let running_id = job_id.clone();
        self.runner.run(Box::new(move || body(&coordinator, &running_id)));
        TransferExecutionOutcome::Submitted { job_id }.to_json()
    }
}
