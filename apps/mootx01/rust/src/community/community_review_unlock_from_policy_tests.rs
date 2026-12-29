use aria_mcp::community_handler::{FirstPartyRecallExportability, FirstPartyRecallPolicy};
use locus_kit::adjectives::AdjectiveSensitivity;

use crate::community::review::CommunityReviewUnlock;

#[test]
fn no_grant_unlocks_elevated_without_an_exportability_restriction() {
    let unlock = CommunityReviewUnlock::from(FirstPartyRecallPolicy::NO_GRANT);

    assert_eq!(unlock.maximum_sensitivity, AdjectiveSensitivity::Elevated);
    assert!(!unlock.exportable_only);
    assert_eq!(unlock.sidecar_scope(), "16");
}

#[test]
fn normal_exportable_only_policy_preserves_both_restrictions() {
    let unlock = CommunityReviewUnlock::from(FirstPartyRecallPolicy::new(
        AdjectiveSensitivity::Normal,
        FirstPartyRecallExportability::ExportableOnly,
    ));

    assert_eq!(unlock.maximum_sensitivity, AdjectiveSensitivity::Normal);
    assert!(unlock.exportable_only);
    assert_eq!(unlock.sidecar_scope(), "0-exportable");
}
