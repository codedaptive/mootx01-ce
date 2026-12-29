//! `CommunityReviewCoordinator::read_state` on an unparseable sidecar.
//!
//! Integration group: it writes review-state.json in a temporary directory
//! and reads it back through the coordinator.

use std::fs;
use std::sync::Arc;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;

use mootx01_cli::community::review::CommunityReviewCoordinator;
use mootx01_cli::test_support::community::review::{CommunityReviewCoordinatorTestAccess, PersistedReviewState, REVIEW_STATE_FILE};
use mootx01_cli::community::review::{CommunityReviewEstate, ReviewExpungeError, ReviewExpungeOutcome};

#[test]
fn unparseable_sidecar_reads_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(REVIEW_STATE_FILE), b"{not json").unwrap();
    let coordinator = CommunityReviewCoordinator::new(Arc::new(NoEstate), dir.path().to_path_buf(), Arc::new(|| 0));
    assert_eq!(coordinator.read_state(), PersistedReviewState::default());
}

struct NoEstate;
impl CommunityReviewEstate for NoEstate {
    fn database_exists(&self) -> bool {
        false
    }
    fn all_drawers(&self) -> Result<Vec<Drawer>, String> {
        Err("absent".into())
    }
    fn expunge(
        &self,
        _: &str,
        _: &str,
        _: AdjectiveSensitivity,
        _: bool,
        _: i64,
    ) -> Result<ReviewExpungeOutcome, ReviewExpungeError> {
        Err(ReviewExpungeError::Other("absent".into()))
    }
}
