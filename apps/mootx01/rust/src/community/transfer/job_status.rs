//! `CommunityTransferCoordinator::job_status`:
//! `moot_community_transfer_job_status`. Its tests are job_status.rs and
//! community_transfer_interrupted_job.rs in tests/integration/community_transfer/, and the Swift twins.

use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::job_status_outcome::JobStatusOutcome;
use super::persisted_job::PersistedJob;
use super::transfer_constants::UNEXPECTED_FAILURE;

impl CommunityTransferCoordinator {
    /// status{jobID, jobState} for a known job, echoing `job_id`; notFound
    /// for any other id; failed{unexpected-failure} when the state lock is
    /// poisoned. Jobs loaded from the sidecar answer as stored after a
    /// restart (mapping: `PersistedJob::job_state`, where a waiting record
    /// without a reason or an unknown state answers failed{unexpected-failure}),
    /// except a job stored as running, which answers waiting{job-interrupted}.
    pub fn job_status(&self, job_id: &str) -> Value {
        match self.with_state(|state| state.jobs.get(job_id).map(PersistedJob::job_state)) {
            Some(Some(job_state)) => JobStatusOutcome::Status { job_id: job_id.to_owned(), job_state },
            Some(None) => JobStatusOutcome::NotFound,
            None => JobStatusOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() },
        }
        .to_json()
    }
}
