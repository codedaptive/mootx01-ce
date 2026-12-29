// codechi:test rit
use super::support::*;

// --- MutationKind round-trip tests ---

#[test]
fn mutate_contest_from_active_becomes_contested() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "contest target", "study");
    assert_eq!(State::from_raw(drawer.adjective_bitmap & 0x3F), State::Active);

    estate
        .mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW)
        .unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Contested,
        "state should be Contested after Contest"
    );
}

#[test]
fn mutate_resolve_from_contested_becomes_active() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "resolve target", "study");
    // Contest first so resolve has a valid source state.
    estate
        .mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW)
        .unwrap();

    estate
        .mutate_at(&drawer.id, MutationKind::Resolve, None, MUTATE_NOW)
        .unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Active,
        "resolve should return a contested row to Active"
    );
}

#[test]
fn mutate_resolve_from_active_throws_guard() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "non-contested", "r");
    let err = estate
        .mutate_at(&drawer.id, MutationKind::Resolve, None, MUTATE_NOW)
        .unwrap_err();
    if let LocusKitError::InvalidContent(msg) = &err {
        assert!(
            msg.contains("resolve") || msg.contains("Contested"),
            "error should mention resolve guard: {msg}"
        );
    } else {
        panic!("expected InvalidContent, got {err:?}");
    }
}

#[test]
fn mutate_supersede_from_active_becomes_superseded() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "supersede target", "study");

    estate
        .mutate_at(&drawer.id, MutationKind::Supersede, None, MUTATE_NOW)
        .unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Superseded,
        "state should be Superseded after Supersede"
    );
}

#[test]
fn mutate_supersede_from_contested_becomes_superseded_with_one_audit_row() {
    // LOCUSKIT_SPEC § 9, `supersede`: SubstrateLib's lifecycle table (2.4.0) admits
    // contested → superseded via Supersede, and Estate::mutate_at adds no
    // guard of its own.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "contested supersede target", "study");
    estate.mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW).unwrap();
    let contested = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(State::from_raw(contested.adjective_bitmap & 0x3F), State::Contested);
    let before = estate.store.audit_events_for_row(&drawer.id).unwrap().len();

    estate.mutate_at(&drawer.id, MutationKind::Supersede, None, MUTATE_NOW).unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Superseded,
        "state should be Superseded after Supersede from Contested"
    );
    assert_eq!(after.adjective_bitmap & !0x3F, contested.adjective_bitmap & !0x3F, "only the state moves");
    assert_eq!(estate.store.audit_events_for_row(&drawer.id).unwrap().len(), before + 1, "one audit row");
}

#[test]
fn mutate_accept_with_canonical_trust_becomes_accepted() {
    use substrate_kernel::bit_field;
    let estate = make_estate();
    let drawer = basic_capture(&estate, "accept target", "study");

    // Lift trust to Canonical (raw 3) so the S-1 guard and gate both pass.
    estate
        .mutate_at(&drawer.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW)
        .unwrap();
    let with_trust = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    let trust = Trust::from_raw(bit_field::extract_field(with_trust.adjective_bitmap, 18, 6));
    assert_eq!(trust, Trust::Canonical);

    estate
        .mutate_at(&drawer.id, MutationKind::Accept, None, MUTATE_NOW)
        .unwrap();

    let after = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        State::from_raw(after.adjective_bitmap & 0x3F),
        State::Accepted,
        "state should be Accepted after Accept with canonical trust"
    );
}

#[test]
fn mutate_accept_with_low_trust_throws_s1_guard() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "low-trust target", "r");
    // Trust defaults to Verbatim (raw 0) — below Canonical (raw 3).
    let err = estate
        .mutate_at(&drawer.id, MutationKind::Accept, None, MUTATE_NOW)
        .unwrap_err();
    if let LocusKitError::InvalidContent(msg) = &err {
        assert!(
            msg.contains("S-1") || msg.contains("canonical") || msg.contains("Canonical"),
            "error should mention S-1 or Canonical trust: {msg}"
        );
    } else {
        panic!("expected InvalidContent, got {err:?}");
    }
}
