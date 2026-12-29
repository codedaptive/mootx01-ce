//! The review fakes and internals: a scripted review estate, drawers at a
//! chosen tier, the coordinator fixture and the sidecar helpers; the sidecar's
//! file name and stored types, and the coordinator's sidecar read and write
//! through an accessor trait.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_review_coordinator_test_access;
mod dispatch;
mod drawer;
mod fake_estate;
mod fixture;
mod group;
mod id;
mod pair;
mod restricted;
mod review_fake_constants;
mod rewrite_generated_at;
mod sc;
mod script;
mod seed_sidecar;
mod session_action;
mod stored_session;
mod unlock;

pub use crate::community::review::persisted_review_state::PersistedReviewState;
pub use crate::community::review::persisted_session::PersistedSession;
pub use crate::community::review::read_state::REVIEW_STATE_FILE;
pub use community_review_coordinator_test_access::CommunityReviewCoordinatorTestAccess;
pub use dispatch::dispatch;
pub use drawer::drawer;
pub use fake_estate::FakeEstate;
pub use fixture::Fixture;
pub use group::group;
pub use id::id;
pub use pair::pair;
pub use restricted::restricted;
pub use review_fake_constants::{MID, NEW, NOW, OLD};
pub use rewrite_generated_at::rewrite_generated_at;
pub use sc::sc;
pub use script::Script;
pub use seed_sidecar::seed_sidecar;
pub use session_action::session_action;
pub use stored_session::stored_session;
pub use unlock::unlock;
