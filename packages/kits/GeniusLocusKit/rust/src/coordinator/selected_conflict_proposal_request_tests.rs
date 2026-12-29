// codechi:test zit
//! Unit tests for selected_conflict_proposal_request.rs.

use super::*;

fn selection() -> SelectedConflictProposal {
    SelectedConflictProposal {
        source_drawer_id: "src-1".into(),
        target_drawer_id: "tgt-2".into(),
        pair_key: "src-1||tgt-2".into(),
        tier: 2,
        renewal_identity: "renew-r".into(),
        label: "label-l".into(),
        replay_identity: "replay-p".into(),
        source_digest: "digest-s".into(),
        evidence_digest: "digest-e".into(),
    }
}

#[test]
fn carries_every_field_unchanged() {
    let request = selection().atomic_request();
    assert_eq!(request.source_drawer_id, "src-1");
    assert_eq!(request.target_drawer_id, "tgt-2");
    assert_eq!(request.pair_key, "src-1||tgt-2");
    assert_eq!(request.tier, 2);
    assert_eq!(request.renewal_identity, "renew-r");
    assert_eq!(request.label, "label-l");
    assert_eq!(request.replay_identity, "replay-p");
    assert_eq!(request.source_digest, "digest-s");
    assert_eq!(request.evidence_digest, "digest-e");
}

#[test]
fn decline_suppresses_uses_the_decline_matrix() {
    let request = selection().atomic_request();
    assert!((request.decline_suppresses)(2, "renew-r", &[(Some(1), "other".into())]));
    assert!((request.decline_suppresses)(2, "renew-r", &[(Some(2), "renew-r".into())]));
    assert!((request.decline_suppresses)(2, "renew-r", &[(Some(2), "renew-r v2".into())]));
    assert!(!(request.decline_suppresses)(2, "renew-r", &[(Some(2), "renew-rx".into())]));
    assert!(!(request.decline_suppresses)(2, "renew-r", &[(Some(3), "renew-r".into())]));
    assert!(!(request.decline_suppresses)(2, "renew-r", &[(None, "renew-r".into())]));
    assert!(!(request.decline_suppresses)(2, "renew-r", &[]));
    assert!((request.decline_suppresses)(2, "other-renew", &[(Some(2), "other-renew".into())]));
    assert!(!(request.decline_suppresses)(1, "renew-r", &[(Some(2), "renew-r".into())]));
}
