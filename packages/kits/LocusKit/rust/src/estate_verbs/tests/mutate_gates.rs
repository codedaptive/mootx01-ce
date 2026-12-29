// codechi:test rit
use super::support::*;

// --- mutate ---

#[test]
fn mutate_confirm_transitions_confirmation_to_user_confirmed() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "to confirm", "study");
    // Freshly captured rows are Unconfirmed.
    assert_eq!(drawer.confirmation(), Confirmation::Unconfirmed);

    estate
        .mutate_at(&drawer.id, MutationKind::Confirm, None, MUTATE_NOW)
        .unwrap();

    // Re-read: the confirmation axis is now UserConfirmed and every
    // other axis is preserved (room/state unchanged).
    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(after.confirmation(), Confirmation::UserConfirmed);
    // room resolved from node tree via parent_node_id.
    let names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&after.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "study");
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Active
    );
}

#[test]
fn mutate_confirm_missing_row_returns_not_found() {
    let estate = make_estate();
    let err = estate
        .mutate_at("no-such-id", MutationKind::Confirm, None, MUTATE_NOW)
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn mutate_reject_from_active_throws_gate_violation() {
    // The automaton permits reject from Pending and Contested (§9.2).
    // Active → reject is still an illegal transition; the gate throws InvalidContent.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "x", "r");
    let err = estate
        .mutate_at(&drawer.id, MutationKind::Reject, None, MUTATE_NOW)
        .unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn mutate_reject_from_contested_becomes_rejected() {
    // Cookbook §9.2: a contested memory judged false is terminally
    // rejectable via Contested → Reject → Rejected.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "contested-reject target", "study");
    // Move to Contested first.
    estate
        .mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW)
        .unwrap();
    let mid = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(mid.adjective_bitmap & 0x3F),
        State::Contested,
        "state should be Contested before reject"
    );
    // Now reject from Contested — must land Rejected.
    estate
        .mutate_at(&drawer.id, MutationKind::Reject, None, MUTATE_NOW)
        .unwrap();
    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Rejected,
        "contested → reject must land Rejected"
    );
}

#[test]
fn mutate_reject_from_accepted_throws_gate_violation() {
    // Accepted has passed review, so a reject verdict on it is illegal
    // (cookbook §9.3 has no reject edge out of accepted); the gate must
    // block it.
    use substrate_kernel::bit_field;
    let estate = make_estate();
    let drawer = basic_capture(&estate, "accepted-reject target", "study");
    // Lift trust to Canonical so the Accept guard passes.
    estate
        .mutate_at(&drawer.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW)
        .unwrap();
    estate
        .mutate_at(&drawer.id, MutationKind::Accept, None, MUTATE_NOW)
        .unwrap();
    let accepted = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(bit_field::extract_field(accepted.adjective_bitmap, 0, 6)),
        State::Accepted
    );
    // Now try to reject — must fail.
    let err = estate
        .mutate_at(&drawer.id, MutationKind::Reject, None, MUTATE_NOW)
        .unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "accepted → reject must be blocked by the gate: {err:?}"
    );
}

#[test]
fn an_accepted_drawer_leaves_accepted_along_its_edges_with_one_audit_row_each() {
    // The lifecycle table admits the cookbook §9.3 edges out of accepted
    // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts).
    use substrate_kernel::bit_field;
    for verb in ["contest", "supersede", "withdraw"] {
        let estate = make_estate();
        let drawer = basic_capture(&estate, "accepted-edge target", "study");
        estate.mutate_at(&drawer.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        estate.mutate_at(&drawer.id, MutationKind::Accept, None, MUTATE_NOW).unwrap();
        let accepted = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
        assert_eq!(State::from_raw(bit_field::extract_field(accepted.adjective_bitmap, 0, 6)), State::Accepted);
        let before = estate.store.audit_events_for_row(&drawer.id).unwrap().len();
        let expected = match verb {
            "contest" => {
                estate.mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW).unwrap();
                State::Contested
            }
            "supersede" => {
                estate.mutate_at(&drawer.id, MutationKind::Supersede, None, MUTATE_NOW).unwrap();
                State::Superseded
            }
            _ => {
                estate.withdraw(&drawer.id, Some("test"), 1_700_000_002).unwrap();
                State::Withdrawn
            }
        };
        let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
        assert_eq!(State::from_raw(bit_field::extract_field(after.adjective_bitmap, 0, 6)), expected, "{verb}");
        assert_eq!(after.adjective_bitmap & !0x3F, accepted.adjective_bitmap & !0x3F, "{verb}: only the state moves");
        assert_eq!(estate.store.audit_events_for_row(&drawer.id).unwrap().len(), before + 1, "{verb}: one audit row");
    }
}
