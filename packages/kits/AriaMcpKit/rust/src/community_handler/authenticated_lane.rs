//! The verified caller of the authenticated lane. Its impl is in
//! `authenticated_lane/authenticated_lane_impl.rs`, a child module so the
//! fields stay private.

mod authenticated_lane_impl;

use uuid::Uuid;

use super::FirstPartyRecallPolicy;

/// The verified caller of `Dispatcher::handle_authenticated` and the recall
/// policy its community and provider calls carry. Its fields are private, so a
/// lane is only ever one of the sessions its impl builds.
pub struct AuthenticatedLane {
    recall_policy: FirstPartyRecallPolicy,
    /// The provider's per-session key: its `moot_memory_list` cursors and
    /// surfaced-recall ledger belong to this session alone.
    session_id: Uuid,
}
