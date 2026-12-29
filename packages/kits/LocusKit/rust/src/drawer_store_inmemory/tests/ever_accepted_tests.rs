// codechi:test rit
//! S-3: a drawer that was ever accepted is never expunged.
use super::*;

// ----------------------------------------------------------------
// LOCUSKIT_SPEC § S-3 protects the row: a drawer that was ever accepted
// is never expunged.
// ----------------------------------------------------------------

#[test]
fn ever_accepted_leaving_accepted_does_not_open_the_erase() {
    for (state, verb) in EVER_EXITS {
        let store = open_store();
        store.add_drawer(&ever_drawer(EVER_TARGET, Uuid::new_v4()), NOW).unwrap();
        accept_then_leave(&store, EVER_TARGET, state, verb);
        let before = store.get_drawer(EVER_TARGET).unwrap().unwrap();
        assert_eq!(State::from_raw(before.adjective_bitmap & 0x3F), state);
        assert!(before.was_ever_accepted(), "{verb:?}: leaving accepted sets bit 31");
        // The mark goes through the gate: the sealed exit event records it.
        let exit_event = store.audit_events_for_row(EVER_TARGET).unwrap().last().cloned().expect("exit event");
        assert_ne!(exit_event.after_bitmaps.1 & DrawerFeatureFlags::EVER_ACCEPTED, 0, "{verb:?}: the exit event records bit 31");
        let events = store.audit_events_for_row(EVER_TARGET).unwrap().len();
        let err = store
            .expunge_gated(EVER_TARGET, "test", None, NOW + 300, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
            .unwrap_err();
        assert_ever_accepted_refusal(err, state);
        let after = store.get_drawer(EVER_TARGET).unwrap().unwrap();
        assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
        assert_eq!(after.content, before.content);
        assert!(after.tombstoned_at.is_none());
        assert_eq!(store.audit_events_for_row(EVER_TARGET).unwrap().len(), events);
    }
}

#[test]
fn ever_accepted_never_accepted_still_expunges_after_a_contest() {
    let store = open_store();
    store.add_drawer(&ever_drawer(EVER_TARGET, Uuid::new_v4()), NOW).unwrap();
    store.mutate_state(EVER_TARGET, State::Contested, RowVerb::Contest, "test", None, NOW + 100).unwrap();
    assert!(!store.get_drawer(EVER_TARGET).unwrap().unwrap().was_ever_accepted());
    let outcome = store
        .expunge_gated(EVER_TARGET, "test", None, NOW + 200, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
        .unwrap();
    assert!(outcome.refused_sibling_ids.is_empty());
    let after = store.get_drawer(EVER_TARGET).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
}

#[test]
fn ever_accepted_audit_trail_alone_protects_a_row_accepted_before_the_bit() {
    let store = open_store();
    store.add_drawer(&ever_drawer(EVER_TARGET, Uuid::new_v4()), NOW).unwrap();
    accept_then_leave(&store, EVER_TARGET, State::Contested, RowVerb::Contest);
    set_operational(&store, EVER_TARGET, 0);
    assert!(!store.get_drawer(EVER_TARGET).unwrap().unwrap().was_ever_accepted(), "fixture: the bit is gone");
    let err = store
        .expunge_gated(EVER_TARGET, "test", None, NOW + 300, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
        .unwrap_err();
    assert_ever_accepted_refusal(err, State::Contested);
}

#[test]
fn ever_accepted_bit_alone_protects_a_synced_row() {
    let store = open_store();
    store.add_drawer(&ever_drawer(EVER_TARGET, Uuid::new_v4()), NOW).unwrap();
    set_operational(&store, EVER_TARGET, DrawerFeatureFlags::EVER_ACCEPTED);
    let err = store
        .expunge_gated(EVER_TARGET, "test", None, NOW + 300, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
        .unwrap_err();
    assert_ever_accepted_refusal(err, State::Active);
}

#[test]
fn ever_accepted_lineage_sibling_is_refused_and_left_byte_identical() {
    for (state, verb) in EVER_EXITS {
        // The head is filed first: a later capture in the lineage would
        // supersede the target, so the target is filed second.
        let store = open_store();
        let lineage = Uuid::new_v4();
        let mut head = ever_drawer(EVER_HEAD, lineage);
        head.filed_at = NOW - 1_000;
        store.add_drawer(&head, NOW - 1_000).unwrap();
        store.add_drawer(&ever_drawer(EVER_TARGET, lineage), NOW).unwrap();
        accept_then_leave(&store, EVER_TARGET, state, verb);
        let before = store.get_drawer(EVER_TARGET).unwrap().unwrap();
        let outcome = store
            .expunge_gated(EVER_HEAD, "test", None, NOW + 300, true, crate::adjectives::AdjectiveSensitivity::Secret, false)
            .unwrap();
        assert_eq!(outcome.refused_sibling_ids, vec![EVER_TARGET.to_string()], "{verb:?}");
        let after = store.get_drawer(EVER_TARGET).unwrap().unwrap();
        assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
        assert_eq!(after.operational_bitmap, before.operational_bitmap);
        assert_eq!(after.content, before.content);
        assert!(after.tombstoned_at.is_none());
        let head_after = store.get_drawer(EVER_HEAD).unwrap().unwrap();
        assert_eq!(head_after.adjective_bitmap & 0x3F, State::Tombstoned.raw_value());
    }
}

#[test]
fn ever_accepted_bit_31_is_sticky_under_a_gated_operational_write() {
    // The gated operational write is the mutate self-loop, which the gate
    // admits on each Cluster-A state; the fixture uses an active row
    // carrying bit 31 (as a synced row would).
    let store = open_store();
    store.add_drawer(&ever_drawer(EVER_TARGET, Uuid::new_v4()), NOW).unwrap();
    set_operational(&store, EVER_TARGET, DrawerFeatureFlags::EVER_ACCEPTED);
    store.mutate_operational(EVER_TARGET, DrawerFeatureFlags::HAS_LINKS, "test", None, NOW + 400).unwrap();
    let after = store.get_drawer(EVER_TARGET).unwrap().unwrap();
    assert!(after.was_ever_accepted(), "a held bit 31 is written back as 1 by the gated operational write");
    assert_ne!(after.operational_bitmap & DrawerFeatureFlags::HAS_LINKS, 0);
    assert_eq!(DrawerFeatureFlags::CLEARED_ON_CONTENT_WRITE & DrawerFeatureFlags::EVER_ACCEPTED, 0);
    assert_eq!(DrawerFeatureFlags::CAPTURE_MASK & DrawerFeatureFlags::EVER_ACCEPTED, 0);
}
