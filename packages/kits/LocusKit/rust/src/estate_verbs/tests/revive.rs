// codechi:test rit
use super::support::*;

// --- revive: complete state semantics (cookbook §9.3 / §6.2) ---

#[test]
fn mutate_revive_from_active_refused_already_live() {
    // Cluster A — already live; revive refuses with a named domain rule.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "cluster-a target", "r");
    let err = estate
        .mutate_at(&drawer.id, MutationKind::Revive, None, MUTATE_NOW)
        .unwrap_err();
    match err {
        LocusKitError::DisciplineViolation { from, reason, .. } => {
            assert_eq!(from, State::Active.raw_value());
            assert!(reason.contains("already live"), "names the rule: {reason}");
        }
        other => panic!("expected DisciplineViolation, got {other:?}"),
    }
}

#[test]
fn mutate_revive_from_withdrawn_becomes_active() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "withdraw target", "r");
    estate.withdraw(&drawer.id, Some("test"), 1_700_000_002).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Withdrawn);
    let before = estate.store.audit_events_for_row(&drawer.id).unwrap().len();

    estate.mutate_at(&drawer.id, MutationKind::Revive, None, MUTATE_NOW).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Active);
    let after = estate.store.audit_events_for_row(&drawer.id).unwrap().len();
    assert_eq!(after, before + 1, "revive appends exactly one audit row");
}

#[test]
fn mutate_revive_from_expired_becomes_active() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "expire target", "r");
    // expire is a dreaming transition, staged via the validated store call.
    estate
        .store
        .mutate_state(&drawer.id, State::Expired, RowVerb::Expire, "t", Some("fixture"), 1_700_000_002)
        .unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Expired);

    estate.mutate_at(&drawer.id, MutationKind::Revive, None, MUTATE_NOW).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Active);
}

#[test]
fn mutate_revive_from_decayed_becomes_active() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "decay target", "r");
    estate
        .store
        .mutate_state(&drawer.id, State::Decayed, RowVerb::Decay, "t", Some("fixture"), 1_700_000_002)
        .unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Decayed);

    estate.mutate_at(&drawer.id, MutationKind::Revive, None, MUTATE_NOW).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Active);
}

#[test]
fn mutate_revive_from_superseded_legal_when_successor_dead() {
    // Successor was itself withdrawn → lineage head vacant → revive LEGAL.
    let estate = make_estate();
    let lineage = Uuid::new_v4();
    let v1 = capture_in_lineage(&estate, "v1", lineage, 1_700_000_001);
    let v2 = capture_in_lineage(&estate, "v2", lineage, 1_700_000_002);
    assert_eq!(state_of(&estate, &v1.id), State::Superseded);
    estate.withdraw(&v2.id, Some("test"), 1_700_000_003).unwrap();

    estate.mutate_at(&v1.id, MutationKind::Revive, None, MUTATE_NOW).unwrap();
    assert_eq!(
        state_of(&estate, &v1.id),
        State::Active,
        "vacant head: superseded predecessor reclaims active"
    );
}

#[test]
fn mutate_revive_from_superseded_refused_with_living_successor() {
    // Successor still live → reviving would create two lineage heads →
    // refuse with the named lineage-conflict domain error.
    let estate = make_estate();
    let lineage = Uuid::new_v4();
    let v1 = capture_in_lineage(&estate, "v1", lineage, 1_700_000_001);
    let v2 = capture_in_lineage(&estate, "v2", lineage, 1_700_000_002);
    assert_eq!(state_of(&estate, &v1.id), State::Superseded);
    assert_eq!(state_of(&estate, &v2.id), State::Active);

    let err = estate.mutate_at(&v1.id, MutationKind::Revive, None, MUTATE_NOW).unwrap_err();
    match err {
        LocusKitError::DisciplineViolation { from, to, reason } => {
            assert_eq!(from, State::Superseded.raw_value());
            assert_eq!(to, State::Active.raw_value());
            assert!(reason.contains("living successor"), "names the conflict: {reason}");
            assert!(reason.contains(&v2.id), "names the successor id: {reason}");
        }
        other => panic!("expected DisciplineViolation, got {other:?}"),
    }
    // v1 stays superseded; the refused revive changed nothing.
    assert_eq!(state_of(&estate, &v1.id), State::Superseded);
}

#[test]
fn mutate_revive_from_tombstoned_refused_unrecoverable() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "tombstone target", "r");
    estate.expunge(&drawer.id, "test", true, 0, true, crate::adjectives::AdjectiveSensitivity::Secret, false).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Tombstoned);

    let err = estate.mutate_at(&drawer.id, MutationKind::Revive, None, MUTATE_NOW).unwrap_err();
    match err {
        LocusKitError::DisciplineViolation { from, reason, .. } => {
            assert_eq!(from, State::Tombstoned.raw_value());
            assert!(
                reason.contains("tombstoned") || reason.contains("unrecoverable"),
                "names the rule: {reason}"
            );
        }
        other => panic!("expected DisciplineViolation, got {other:?}"),
    }
}
