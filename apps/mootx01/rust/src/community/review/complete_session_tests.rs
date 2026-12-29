// codechi:test zut
//! CommunityReviewCoordinator::complete_session: Swift's completion summary
//! text. The durable receipt's tests are in
//! tests/integration/community_review_state/complete_session.rs.

use super::*;

#[test]
fn summary_without_actions_names_only_resolutions() {
    assert_eq!(completion_summary("morning", 0, 1), "Morning review completed and 1 duplicate resolution.");
    assert_eq!(completion_summary("weekly", 0, 0), "Weekly review completed.");
}
