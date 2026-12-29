//! `CommunityReviewUnlock::hidden_count`: the number of review records a
//! caller's unlock hides (LOCUSKIT_SPEC § B-8c, R-363), reported as the review
//! session's `skippedCount` so the Review Center can say how many it does not
//! show without naming them.

use locus_kit::drawer::Drawer;

use super::community_review_unlock::CommunityReviewUnlock;

impl CommunityReviewUnlock {
    /// The number of `drawers` a review session would list but this unlock
    /// does not admit. Only active drawers count: the review engine's own
    /// filter drops tombstoned drawers and system-origin drawers (`added_by`
    /// prefixed `system:`), so those are never review records and never
    /// hidden ones.
    pub(crate) fn hidden_count(&self, drawers: &[Drawer]) -> usize {
        drawers
            .iter()
            .filter(|drawer| {
                drawer.tombstoned_at.is_none() && !drawer.added_by.starts_with("system:") && !self.admits(drawer)
            })
            .count()
    }
}

#[cfg(test)]
#[path = "hidden_count_tests.rs"]
mod tests;
