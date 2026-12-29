// codechi:test zit
use super::support::*;

// --- withdraw ---

#[test]
fn withdraw_not_found_returns_error() {
    let estate = make_estate();
    let err = estate
        .withdraw("no-such-id", None, 1_700_000_000)
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn withdraw_transitions_state_to_withdrawn() {
    let estate = make_estate();
    let d = basic_capture(&estate, "will be withdrawn", "office");
    estate
        .withdraw(&d.id, Some("test reason"), 1_700_000_002)
        .unwrap();
    let updated = estate.store.get_drawer(&d.id).unwrap().unwrap();
    let state = State::from_raw(updated.adjective_bitmap & 0x3F);
    assert_eq!(state, State::Withdrawn);
}
