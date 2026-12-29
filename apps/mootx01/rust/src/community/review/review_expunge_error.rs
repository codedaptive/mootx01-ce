//! `ReviewExpungeError`: why an estate expunge failed, as the review reads it.
//!
//! No test file of its own: a plain enum with no behaviour;
//! tests/integration/community_review_state/resolve_duplicate.rs covers how the
//! review reads it.

/// Why an expunge failed.
#[derive(Debug, Clone)]
pub enum ReviewExpungeError {
    /// The drawer was ever accepted and the estate keeps it (LOCUSKIT_SPEC § S-3).
    EverAcceptedRefused,
    Other(String),
}
