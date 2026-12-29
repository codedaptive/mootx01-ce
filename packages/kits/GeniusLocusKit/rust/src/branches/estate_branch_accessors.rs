// estate_branch_accessors.rs — EstateBranch's read accessors and the
// branch-only capture and recall paths.

use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

use super::{BranchError, BranchStatus, EstateBranch};

impl EstateBranch {
    /// Current lifecycle status. A disqualified branch reports `Active`.
    pub fn status(&self) -> BranchStatus {
        self.status
    }

    /// The reason this branch was disqualified with, or `None` if it is not
    /// disqualified. Cleared by `discard`, which also releases the rows.
    pub fn disqualification_reason(&self) -> Option<&str> {
        self.disqualification_reason.as_deref()
    }

    /// True when a disqualification reason is recorded. Computed from the
    /// reason, so it cannot disagree with it.
    pub fn is_disqualified(&self) -> bool {
        self.disqualification_reason.is_some()
    }

    /// The parent estate's UUID — used by the coordinator's E-2 guard to
    /// confirm a promotion/merge targets the branch's actual parent.
    pub(crate) fn parent_estate_uuid(&self) -> Uuid {
        self.parent_estate.estate_uuid()
    }

    /// The branch estate (read-only) — the coordinator reads it to derive a
    /// child branch (branch-of-branch).
    pub(crate) fn branch_estate(&self) -> &Estate {
        &self.branch_estate
    }

    /// The branch estate, for tests outside this crate (test seam). Compiled
    /// only for this crate's tests and builds with the `test-seams` feature.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn branch_estate_for_tests(&self) -> &Estate {
        &self.branch_estate
    }

    /// Capture a new drawer into this branch estate only. The parent is
    /// untouched (GLK SPEC I-7).
    pub fn capture(&self, frame: CaptureFrame, now: i64) -> Result<Drawer, BranchError> {
        Ok(self.branch_estate.capture(frame, now)?)
    }

    /// Recall all rows from this branch estate.
    pub fn recall(&self, now: i64) -> Vec<Drawer> {
        Self::recall_all(&self.branch_estate, now)
    }

    /// Recall from this branch estate with a caller-supplied frame — the
    /// per-query read path the migration benchmark uses (read-only; the
    /// parent is never touched).
    pub fn recall_with(&self, frame: RecallFrame, now: i64) -> Vec<Drawer> {
        self.branch_estate.recall(frame, now).collect_all()
    }
}
