//! `GlkReviewEstate`: the review estate over the estate the serve has already
//! opened, through GeniusLocusKit's coordinator.
//!
//! No test file of its own: it needs a real opened estate, which is an
//! integration test; `review_expunge_result_tests.rs` covers how its expunge
//! result is read.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;

use super::review::{CommunityReviewEstate, ReviewExpungeError, ReviewExpungeOutcome};
use super::review_expunge_result::review_expunge_result;
use super::served_estate::ServedEstate;

const POISONED: &str = "the estate coordinator's lock is poisoned";

/// Each call takes the coordinator's lock; a poisoned lock is returned as an
/// error, never a panic.
pub struct GlkReviewEstate {
    served: ServedEstate,
}

impl GlkReviewEstate {
    pub fn new(served: ServedEstate) -> Self {
        Self { served }
    }
}

impl CommunityReviewEstate for GlkReviewEstate {
    fn database_exists(&self) -> bool {
        self.served.database_path.exists()
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, String> {
        let coordinator = self.served.coordinator.lock().map_err(|_| POISONED.to_string())?;
        coordinator.all_drawers(&self.served.handle).map_err(|error| error.to_string())
    }

    /// The review's call is its confirmation, so `confirmation` is always true.
    fn expunge(
        &self,
        row_id: &str,
        reason: &str,
        sensitivity_ceiling: AdjectiveSensitivity,
        exportable_only: bool,
        now_ms: i64,
    ) -> Result<ReviewExpungeOutcome, ReviewExpungeError> {
        let coordinator =
            self.served.coordinator.lock().map_err(|_| ReviewExpungeError::Other(POISONED.to_string()))?;
        review_expunge_result(coordinator.expunge(
            &self.served.handle,
            row_id,
            reason,
            true,
            now_ms,
            sensitivity_ceiling,
            exportable_only,
        ))
    }
}
