//! `CommunityReviewUnlock` from AriaMcpKit's `FirstPartyRecallPolicy`: the
//! verified lane's recall policy becomes the review tools' unlock (Swift
//! `CommunityReviewUnlock.init(_:)`, CommunityReviewUnlock+FirstPartyRecallPolicy.swift).

use aria_mcp::community_handler::{FirstPartyRecallExportability, FirstPartyRecallPolicy};

use crate::community::review::CommunityReviewUnlock;

impl From<FirstPartyRecallPolicy> for CommunityReviewUnlock {
    /// The policy's ceiling, and exportable-only exactly when the policy is.
    fn from(policy: FirstPartyRecallPolicy) -> Self {
        CommunityReviewUnlock::new(
            policy.maximum_sensitivity,
            policy.exportability == FirstPartyRecallExportability::ExportableOnly,
        )
    }
}

#[cfg(test)]
#[path = "community_review_unlock_from_policy_tests.rs"]
mod tests;
