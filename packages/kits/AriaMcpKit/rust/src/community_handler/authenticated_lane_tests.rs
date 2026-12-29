// codechi:test rit
use locus_kit::adjectives::AdjectiveSensitivity;
use super::{AuthenticatedLane, FirstPartyRecallExportability, ManagerLaneCapability};

#[test]
fn manager_session_has_fresh_session_and_elevated_unfiltered_recall() {
    let capability = ManagerLaneCapability::issue();
    let first = AuthenticatedLane::manager_session(&capability);
    let second = AuthenticatedLane::manager_session(&capability);
    assert_ne!(first.session_id(), second.session_id());
    for lane in [first, second] {
        let policy = lane.recall_policy();
        assert_eq!(policy.maximum_sensitivity, AdjectiveSensitivity::Elevated);
        assert_eq!(policy.exportability, FirstPartyRecallExportability::Any);
    }
}
