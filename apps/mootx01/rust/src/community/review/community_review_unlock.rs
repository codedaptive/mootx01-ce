//! `CommunityReviewUnlock`: the caller's unlock for one review call, its
//! sidecar scope and which drawers it admits.

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use locus_kit::drawer::Drawer;

/// The caller's real unlock for one review call: the highest tier it may read
/// and whether it may see only public drawers. It comes from the verified
/// dispatcher, never from the request arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunityReviewUnlock {
    pub maximum_sensitivity: AdjectiveSensitivity,
    pub exportable_only: bool,
}

impl CommunityReviewUnlock {
    pub fn new(maximum_sensitivity: AdjectiveSensitivity, exportable_only: bool) -> Self {
        Self { maximum_sensitivity, exportable_only }
    }

    /// The sidecar scope of this unlock, for example `16` or `16-exportable`.
    pub fn sidecar_scope(&self) -> String {
        let suffix = if self.exportable_only { "-exportable" } else { "" };
        format!("{}{suffix}", self.maximum_sensitivity.raw_value())
    }

    /// Whether the caller may read `drawer`: its tier, read up (an off-tier raw
    /// counts as the next tier above it), is within the unlock, and it is public
    /// when the caller is exportable-only.
    pub fn admits(&self, drawer: &Drawer) -> bool {
        drawer.adjective_sensitivity_read_up().raw_value() <= self.maximum_sensitivity.raw_value()
            && (!self.exportable_only || drawer.exportability() == AdjectiveExportability::Public)
    }
}

#[cfg(test)]
#[path = "community_review_unlock_tests.rs"]
mod tests;
