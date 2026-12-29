//! `PersistedJob`: one job record in `transfer-jobs.json`.

use serde::{Deserialize, Serialize};

use super::cancellation_stage::CancellationStage;
use super::transfer_constants::UNEXPECTED_FAILURE;
use super::transfer_counts::TransferCounts;
use super::transfer_job_state::TransferJobState;

/// Swift's Codable `PersistedJob`, key for key, so either port reads the
/// other's sidecar. `kind`, `planToken`, `stateKind` and `created` must be
/// present; every other field is omitted when absent. Unknown keys are ignored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedJob {
    /// `import` or `export`.
    pub(super) kind: String,
    pub(super) plan_token: String,
    /// `queued`, `running`, `waiting`, `completed`, `failed` or `cancelled`.
    pub(super) state_kind: String,
    /// ISO 8601 UTC to the second.
    pub(super) created: String,
    /// Import: the seed file's `file://` URL text.
    #[serde(rename = "sourceURL", skip_serializing_if = "Option::is_none")]
    pub(super) source_url: Option<String>,
    /// Export: the destination directory's `file://` URL text.
    #[serde(rename = "destURL", skip_serializing_if = "Option::is_none")]
    pub(super) dest_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) dest_file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) scope_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) processed: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) total: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) counts_transferred: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) counts_skipped: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) counts_conflicted: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) counts_excluded: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) counts_failed: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) receipt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) failed_reason: Option<String>,
    /// `beforeCommit`, `duringCommit` or `afterCommit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_transferred: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_skipped: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_conflicted: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_excluded: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cancel_failed: Option<usize>,
    /// Waiting: the reason code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) waiting_reason: Option<String>,
}

impl PersistedJob {
    /// The job's state, as Swift's `jobState()`: an unknown `stateKind` is
    /// failed{unexpected-failure}, and so is a `waiting` record without a
    /// `waitingReason`, which is corrupt; absent counts are 0 and an absent
    /// receipt ""; a failed job carries `partial` only when
    /// `countsTransferred` is set.
    pub fn job_state(&self) -> TransferJobState {
        match self.state_kind.as_str() {
            "queued" => TransferJobState::Queued,
            "running" => TransferJobState::Running { processed: self.processed, total: self.total },
            "waiting" => match &self.waiting_reason {
                Some(reason) => TransferJobState::Waiting { reason: reason.clone() },
                None => TransferJobState::Failed { reason: UNEXPECTED_FAILURE.to_owned(), partial: None },
            },
            "completed" => TransferJobState::Completed {
                counts: self.counts(),
                receipt: self.receipt.clone().unwrap_or_default(),
            },
            "failed" => TransferJobState::Failed {
                reason: self.failed_reason.clone().unwrap_or_else(|| UNEXPECTED_FAILURE.to_owned()),
                partial: self.counts_transferred.map(|_| self.counts()),
            },
            "cancelled" => TransferJobState::Cancelled { stage: self.cancellation_stage() },
            _ => TransferJobState::Failed { reason: UNEXPECTED_FAILURE.to_owned(), partial: None },
        }
    }

    fn counts(&self) -> TransferCounts {
        TransferCounts {
            transferred: self.counts_transferred.unwrap_or(0),
            skipped: self.counts_skipped.unwrap_or(0),
            conflicted: self.counts_conflicted.unwrap_or(0),
            excluded: self.counts_excluded.unwrap_or(0),
            failed: self.counts_failed.unwrap_or(0),
        }
    }

    /// An absent or unknown `cancelStage` is `beforeCommit`.
    fn cancellation_stage(&self) -> CancellationStage {
        let counts = TransferCounts {
            transferred: self.cancel_transferred.unwrap_or(0),
            skipped: self.cancel_skipped.unwrap_or(0),
            conflicted: self.cancel_conflicted.unwrap_or(0),
            excluded: self.cancel_excluded.unwrap_or(0),
            failed: self.cancel_failed.unwrap_or(0),
        };
        match self.cancel_stage.as_deref() {
            Some("duringCommit") => CancellationStage::DuringCommit { counts },
            Some("afterCommit") => CancellationStage::AfterCommit { counts },
            _ => CancellationStage::BeforeCommit,
        }
    }
}

#[cfg(test)] #[path = "persisted_job_tests.rs"] mod tests;
