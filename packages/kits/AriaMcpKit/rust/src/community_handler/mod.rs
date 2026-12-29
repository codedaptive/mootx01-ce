//! The community-tool hook, the authenticated lane, and the recall policy an
//! authenticated call carries.
//!
//! Twin of Swift `CommunityToolHandler`, `FirstPartyRecallPolicy` and
//! `FirstPartyRecallExportability` (`Sources/AriaMCP/CommunityToolHandler.swift`,
//! `FirstPartyRecallPolicy.swift`, `FirstPartyRecallExportability.swift`). A host
//! hands its handler to the dispatcher (`Dispatcher::with_community_handler`);
//! only `Dispatcher::handle_authenticated` lists or dispatches its tools, beside
//! the first-party provider (`crate::first_party_provider`). The open lanes
//! (`Dispatcher::handle`: stdio, the HTTP loopback route) reach neither.

mod authenticated_lane;
mod community_tool_handler;
mod first_party_recall_exportability;
mod first_party_recall_policy;
mod manager_lane_capability;

#[cfg(test)]
mod authenticated_lane_tests;
#[cfg(test)]
mod first_party_recall_exportability_tests;
#[cfg(test)]
mod first_party_recall_policy_tests;

pub use authenticated_lane::AuthenticatedLane;
pub use community_tool_handler::CommunityToolHandler;
pub use first_party_recall_exportability::FirstPartyRecallExportability;
pub use first_party_recall_policy::FirstPartyRecallPolicy;
pub use manager_lane_capability::ManagerLaneCapability;
