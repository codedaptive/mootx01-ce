//! `ReviewExpungeOutcome`: what one estate expunge did, as the review reads it.
//!
//! No test file of its own: a plain record with no behaviour;
//! tests/integration/community_review_state/resolve_duplicate.rs covers how the
//! review reads it.

/// What one estate expunge did (GeniusLocusKit's expunge outcome, as the
/// review reads it).
#[derive(Debug, Clone, Default)]
pub struct ReviewExpungeOutcome {
    pub tombstoned_count: usize,
    pub refused_sibling_ids: Vec<String>,
    pub skipped_above_unlock: usize,
    pub skipped_not_exportable: usize,
}
