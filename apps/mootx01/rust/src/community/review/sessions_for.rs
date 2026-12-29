//! `sessions_for`: the stored sessions built under one unlock.

use super::community_review_unlock::CommunityReviewUnlock;
use super::persisted_review_state::PersistedReviewState;
use super::persisted_session::PersistedSession;

/// The sessions built under `unlock`, by session id.
pub(super) fn sessions_for<'a>(
    state: &'a PersistedReviewState,
    unlock: &CommunityReviewUnlock,
) -> impl Iterator<Item = (&'a str, &'a PersistedSession)> {
    let suffix = format!("@{}", unlock.sidecar_scope());
    state.sessions.iter().filter_map(move |(key, session)| key.strip_suffix(suffix.as_str()).map(|id| (id, session)))
}

#[cfg(test)] #[path = "sessions_for_tests.rs"] mod tests;
