//! `CommunityTransferCoordinator::start_job`: a job body's first step.

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::persisted_job::PersistedJob;
use super::save_jobs::save_jobs;

impl CommunityTransferCoordinator {
    /// Reads the job's cancel request and records the job's start in one lock
    /// section, then saves the sidecar, so no reader sees a cancelled job as
    /// running. Answers true when the body may write.
    ///
    /// The record is the one Swift's two actor steps leave (`updateJobState`
    /// then, when cancelled, `finishJobCancelled`): `total` set, no
    /// `processed`, and either running or cancelled{beforeCommit} with no
    /// counts. A poisoned lock answers false, so the body writes nothing it
    /// could not record.
    pub(crate) fn start_job(&self, job_id: &str, total: Option<usize>) -> bool {
        self.with_state(|state| {
            let cancelled = state.cancel_requested.contains(job_id);
            if let Some(job) = state.jobs.get_mut(job_id) {
                record_start(job, total, cancelled);
                save_jobs(&self.layout_dir, &state.jobs);
            }
            !cancelled
        })
        .unwrap_or(false)
    }
}

fn record_start(job: &mut PersistedJob, total: Option<usize>, cancelled: bool) {
    job.processed = None;
    job.total = total;
    if !cancelled {
        job.state_kind = "running".to_owned();
        return;
    }
    job.state_kind = "cancelled".to_owned();
    job.cancel_stage = Some("beforeCommit".to_owned());
    job.cancel_transferred = None;
    job.cancel_skipped = None;
    job.cancel_conflicted = None;
    job.cancel_excluded = None;
    job.cancel_failed = None;
}
