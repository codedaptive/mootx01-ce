//! `CommunityReviewCoordinator::admitted_and_hidden_drawers`: the drawers an
//! unlock admits and the number it hides, from one read of the estate.

use locus_kit::drawer::Drawer;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;

impl CommunityReviewCoordinator {
    /// The drawers `unlock` admits and its hidden count
    /// (`CommunityReviewUnlock::hidden_count`) over the same read, or `None`
    /// when the estate is absent or unreadable. One read keeps the session and
    /// its `skippedCount` from seeing two different estates.
    pub(super) fn admitted_and_hidden_drawers(&self, unlock: &CommunityReviewUnlock) -> Option<(Vec<Drawer>, usize)> {
        if !self.estate.database_exists() {
            return None;
        }
        let drawers = self.estate.all_drawers().ok()?;
        let hidden = unlock.hidden_count(&drawers);
        Some((drawers.into_iter().filter(|drawer| unlock.admits(drawer)).collect(), hidden))
    }
}

#[cfg(test)]
#[path = "admitted_and_hidden_drawers_tests.rs"]
mod tests;
