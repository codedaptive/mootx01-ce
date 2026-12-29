//! `CommunityReviewCoordinatorTestAccess`: the coordinator's sidecar read and
//! write for tests outside the crate. The methods are crate-private on the
//! coordinator; this trait has the same names, so a test body calls
//! `coordinator.read_state()` with the trait in scope.

use crate::community::review::persisted_review_state::PersistedReviewState;
use crate::community::review::{CommunityReviewCoordinator, ReviewStateWriteError};

pub trait CommunityReviewCoordinatorTestAccess {
    /// The sidecar, or an empty state when it is missing or unparseable.
    fn read_state(&self) -> PersistedReviewState;
    /// Writes the sidecar through a temp file and a rename.
    fn write_state(&self, state: &PersistedReviewState) -> Result<(), ReviewStateWriteError>;
}

impl CommunityReviewCoordinatorTestAccess for CommunityReviewCoordinator {
    fn read_state(&self) -> PersistedReviewState {
        CommunityReviewCoordinator::read_state(self)
    }

    fn write_state(&self, state: &PersistedReviewState) -> Result<(), ReviewStateWriteError> {
        CommunityReviewCoordinator::write_state(self, state)
    }
}
