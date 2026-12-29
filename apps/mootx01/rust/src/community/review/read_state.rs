//! `CommunityReviewCoordinator::read_state`: reads the review sidecar,
//! `review-state.json` in the coordinator's layout directory.

use std::fs;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::persisted_review_state::PersistedReviewState;

pub const REVIEW_STATE_FILE: &str = "review-state.json";

impl CommunityReviewCoordinator {
    /// The sidecar, or an empty state when it is missing or unparseable.
    pub(crate) fn read_state(&self) -> PersistedReviewState {
        fs::read(self.layout_dir.join(REVIEW_STATE_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
}
