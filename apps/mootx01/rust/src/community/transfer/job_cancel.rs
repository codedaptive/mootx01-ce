//! `CommunityTransferCoordinator::job_cancel`:
//! `moot_community_transfer_job_cancel`.
//!
//! No test file of its own: the Swift twin `cancelBeforeCommit`,
//! import_execute.rs, export_execute.rs, job_status.rs and start_job.rs in
//! tests/integration/community_transfer/ check an unknown id and a queued,
//! running, completed, failed and cancelled job; no test cancels a waiting job.

use serde_json::Value;

use super::cancellation_stage::CancellationStage;
use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::job_cancel_outcome::JobCancelOutcome;
use super::save_jobs::save_jobs;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_job_state::TransferJobState;
use super::transfer_state::TransferState;

impl CommunityTransferCoordinator {
    /// Cancels a job (Swift `jobCancel`): notFound for an unknown id;
    /// alreadyComplete for a completed or failed job; cancelled{its stage}
    /// for a cancelled one. Else the cancel request is set: a queued job is
    /// recorded cancelled{beforeCommit} at once; a running job is answered
    /// cancelled{beforeCommit} and records its own stage when its write ends;
    /// a waiting job is answered cancelled{beforeCommit} too, but has no job
    /// body to record a stage, so its record stays waiting.
    pub fn job_cancel(&self, job_id: &str) -> Value {
        self.with_state(|state| self.cancelled(state, job_id))
            .unwrap_or_else(|| JobCancelOutcome::Failed { reason: UNEXPECTED_FAILURE.to_owned() })
            .to_json()
    }

    fn cancelled(&self, state: &mut TransferState, job_id: &str) -> JobCancelOutcome {
        let Some(job) = state.jobs.get_mut(job_id) else { return JobCancelOutcome::NotFound };
        match job.state_kind.as_str() {
            "completed" | "failed" => return JobCancelOutcome::AlreadyComplete,
            "cancelled" => {
                return match job.job_state() {
                    TransferJobState::Cancelled { stage } => JobCancelOutcome::Cancelled { stage },
                    _ => JobCancelOutcome::AlreadyComplete,
                }
            }
            "queued" => {
                job.state_kind = "cancelled".to_owned();
                job.cancel_stage = Some("beforeCommit".to_owned());
                state.cancel_requested.insert(job_id.to_owned());
                save_jobs(&self.layout_dir, &state.jobs);
            }
            _ => {
                state.cancel_requested.insert(job_id.to_owned());
            }
        }
        JobCancelOutcome::Cancelled { stage: CancellationStage::BeforeCommit }
    }
}
