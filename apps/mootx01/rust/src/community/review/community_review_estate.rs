//! `CommunityReviewEstate`: the estate as the review reaches it.
//!
//! No test file of its own: a trait with no default bodies; `FakeEstate` in
//! test_support/community/review/fake_estate.rs implements it.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;

use super::review_expunge_error::ReviewExpungeError;
use super::review_expunge_outcome::ReviewExpungeOutcome;

/// The estate as the review reaches it (Swift: the daemon's
/// `CommunityEstateHost` and its GeniusLocusKit handle).
pub trait CommunityReviewEstate: Send + Sync {
    /// Whether the estate database exists; a review call never creates it.
    fn database_exists(&self) -> bool;
    /// Every drawer in the estate, tombstoned ones included.
    fn all_drawers(&self) -> Result<Vec<Drawer>, String>;
    /// Tombstones the drawer stored as `row_id` under the caller's unlock. The
    /// review's call is its confirmation: a production adapter must pass
    /// `confirmation: true` to GeniusLocusKit's `EstateCoordinator::expunge`,
    /// and must map `VerbDispatchError::Verb(VerbError::EverAcceptedRefused { .. })`
    /// to `ReviewExpungeError::EverAcceptedRefused` by its typed case, never by
    /// its text. `crate::community::GlkReviewEstate` is that adapter.
    fn expunge(
        &self,
        row_id: &str,
        reason: &str,
        sensitivity_ceiling: AdjectiveSensitivity,
        exportable_only: bool,
        now_ms: i64,
    ) -> Result<ReviewExpungeOutcome, ReviewExpungeError>;
}
