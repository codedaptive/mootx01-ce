//! `sidecar_key`: a session's `<session id>@<unlock scope>` key in the review
//! sidecar, so callers at different unlocks never share a session.

use super::community_review_unlock::CommunityReviewUnlock;

pub(super) fn sidecar_key(session_id: &str, unlock: &CommunityReviewUnlock) -> String {
    format!("{session_id}@{}", unlock.sidecar_scope())
}

#[cfg(test)] #[path = "sidecar_key_tests.rs"] mod tests;
