//! `CommunityTransferCoordinator::finish_job`: a job body's last step.
//!
//! No test file of its own: import_execute.rs and export_execute.rs in
//! tests/integration/community_transfer/ check each ending's record.

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::persisted_job::PersistedJob;
use super::save_jobs::save_jobs;
use super::transfer_counts::TransferCounts;

impl CommunityTransferCoordinator {
    /// Records how the estate write ended, saving the sidecar. `Err(reason)`
    /// is failed{reason} with no partial counts, whether or not a cancel was
    /// asked, as Swift's `catch` ends it. `Ok((counts, receipt))` is
    /// cancelled{afterCommit, counts} when a cancel was asked, else completed
    /// with the counts and receipt. The cancel request is read under the same
    /// lock as the record is written, so a cancel answered while the job ran
    /// ends cancelled when the transfer succeeded and failed when it failed.
    pub(super) fn finish_job(&self, job_id: &str, ended: Result<(TransferCounts, String), String>) {
        self.with_state(|state| {
            let cancelled = state.cancel_requested.contains(job_id);
            if let Some(job) = state.jobs.get_mut(job_id) {
                record_ending(job, ended, cancelled);
                save_jobs(&self.layout_dir, &state.jobs);
            }
        });
    }
}

fn record_ending(job: &mut PersistedJob, ended: Result<(TransferCounts, String), String>, cancelled: bool) {
    match ended {
        Err(reason) => {
            job.state_kind = "failed".to_owned();
            job.failed_reason = Some(reason);
        }
        Ok((counts, _)) if cancelled => {
            job.state_kind = "cancelled".to_owned();
            job.cancel_stage = Some("afterCommit".to_owned());
            job.cancel_transferred = Some(counts.transferred);
            job.cancel_skipped = Some(counts.skipped);
            job.cancel_conflicted = Some(counts.conflicted);
            job.cancel_excluded = Some(counts.excluded);
            job.cancel_failed = Some(counts.failed);
        }
        Ok((counts, receipt)) => {
            job.state_kind = "completed".to_owned();
            job.counts_transferred = Some(counts.transferred);
            job.counts_skipped = Some(counts.skipped);
            job.counts_conflicted = Some(counts.conflicted);
            job.counts_excluded = Some(counts.excluded);
            job.counts_failed = Some(counts.failed);
            job.receipt = Some(receipt);
        }
    }
}
