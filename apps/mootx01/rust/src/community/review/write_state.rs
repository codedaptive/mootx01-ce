//! `CommunityReviewCoordinator::write_state`: writes the review sidecar,
//! `review-state.json` in the coordinator's layout directory.

use std::fs;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::persisted_review_state::PersistedReviewState;
use super::read_state::REVIEW_STATE_FILE;
use super::review_state_write_error::ReviewStateWriteError;
use crate::core::platform_log::{report_event, Level};

impl CommunityReviewCoordinator {
    /// Writes through a temp file and a rename. A failed write is logged, the
    /// temp file removed, and the error returned so the endpoint answers it as
    /// a failure (S-648).
    pub(crate) fn write_state(&self, state: &PersistedReviewState) -> Result<(), ReviewStateWriteError> {
        let path = self.layout_dir.join(REVIEW_STATE_FILE);
        let temp = self.layout_dir.join(format!("{REVIEW_STATE_FILE}.tmp"));
        let written = serde_json::to_vec_pretty(state)
            .map_err(ReviewStateWriteError::Encode)
            .and_then(|bytes| fs::write(&temp, bytes).map_err(ReviewStateWriteError::Io))
            .and_then(|()| fs::rename(&temp, &path).map_err(ReviewStateWriteError::Io));
        if let Err(error) = &written {
            let _ = fs::remove_file(&temp);
            report_event(Level::Error, &format!("community review: state write failed: {error}"));
        }
        written
    }
}
