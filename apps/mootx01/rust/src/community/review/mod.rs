//! The six Community review endpoints (dashboard, session, apply, reverse,
//! resolve duplicate, complete). Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/CommunityReviewCoordinator.swift and
//! the review outcomes in the Review*.swift model files.
//!
//! The coordinator keeps its sessions in `review-state.json` in its layout
//! directory, keyed `<session id>@<unlock scope>` so callers at different
//! unlocks never share a session (LOCUSKIT_SPEC § B-8c). It reaches the estate
//! only through a `CommunityReviewEstate` and builds every session with the
//! deterministic engine in `crate::review`. Each endpoint is one
//! `impl CommunityReviewCoordinator` file, and so is the one estate read the
//! session takes (`admitted_and_hidden_drawers`); `hidden_count` counts what an
//! unlock hides, and `review_session_outcome` is the session's answer.
//! `review_dispatch` and `review_tool_specs` serve the review tools for
//! `CommunityDispatch`.
//! The endpoint tests' shared fakes are in
//! `crate::test_support::community::review`.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod action_outcome;
mod admitted_and_hidden_drawers;
mod apply_action;
mod community_review_coordinator;
mod community_review_estate;
mod community_review_unlock;
mod complete_session;
mod dashboard;
mod drawer_input;
mod envelope;
mod find_validated_group;
mod fingerprint;
mod hidden_count;
mod is_valid_action;
pub(crate) mod persisted_review_state;
pub(crate) mod persisted_session;
pub(crate) mod read_state;
mod receipt;
mod reencode_fractional_iso8601;
mod reencode_iso8601;
mod resolution_tally;
mod resolve_duplicate;
mod reverse_action;
mod review_dispatch;
mod review_expunge_error;
mod review_expunge_outcome;
mod review_session;
mod review_session_outcome;
mod review_state_write_error;
mod review_tool_specs;
mod sessions_for;
mod sidecar_key;
mod validated_group;
mod write_state;

pub use community_review_coordinator::CommunityReviewCoordinator;
pub use community_review_estate::CommunityReviewEstate;
pub use community_review_unlock::CommunityReviewUnlock;
pub use review_expunge_error::ReviewExpungeError;
pub use review_expunge_outcome::ReviewExpungeOutcome;
pub use review_state_write_error::ReviewStateWriteError;
pub(crate) use review_dispatch::review_dispatch;
pub(crate) use review_tool_specs::review_tool_specs;
