//! The LAN internals the integration group reaches: the tools' routes, and the
//! coordinator's refresh refusal switch through an accessor trait.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_lan_coordinator_test_access;

pub use crate::community::lan::lan_dispatch::lan_dispatch;
pub use community_lan_coordinator_test_access::CommunityLanCoordinatorTestAccess;
