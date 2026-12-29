// codechi:test zit
use super::support::*;

// --- S-40: an adjective correction is refused unless the drawer is active ---
//
// Each correction kind is admitted only on an active drawer. On any other
// state, whatever the value, the verb refuses with a DisciplineViolation whose
// `from` and `to` are both the drawer's own state raw. A refused correction
// changes no bitmap and appends no audit row.

#[test]
fn correction_on_a_pending_drawer_is_refused_with_the_held_value() {
    let estate = make_estate();
    let id = pending_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Pending, "fixture: the drawer is pending");
    assert_eq!(axis_values_of(&estate, &id), CAPTURE_HELD, "fixture: the drawer holds the capture defaults");
    assert_all_corrections_refused(&estate, &id, State::Pending, CAPTURE_HELD);
}

#[test]
fn correction_on_a_pending_drawer_is_refused_with_another_value() {
    let estate = make_estate();
    let id = pending_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Pending, "fixture: the drawer is pending");
    assert_eq!(axis_values_of(&estate, &id), CAPTURE_HELD, "fixture: the drawer holds the capture defaults");
    assert_all_corrections_refused(&estate, &id, State::Pending, CAPTURE_ANOTHER);
}

#[test]
fn correction_on_a_contested_drawer_is_refused_with_the_held_value() {
    let estate = make_estate();
    let id = contested_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Contested, "fixture: the drawer is contested");
    assert_eq!(axis_values_of(&estate, &id), CAPTURE_HELD, "fixture: the drawer holds the capture defaults");
    assert_all_corrections_refused(&estate, &id, State::Contested, CAPTURE_HELD);
}

#[test]
fn correction_on_a_contested_drawer_is_refused_with_another_value() {
    let estate = make_estate();
    let id = contested_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Contested, "fixture: the drawer is contested");
    assert_eq!(axis_values_of(&estate, &id), CAPTURE_HELD, "fixture: the drawer holds the capture defaults");
    assert_all_corrections_refused(&estate, &id, State::Contested, CAPTURE_ANOTHER);
}

#[test]
fn correction_on_an_accepted_drawer_is_refused_with_the_held_value() {
    let estate = make_estate();
    let id = accepted_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Accepted, "fixture: the drawer is accepted");
    assert_eq!(axis_values_of(&estate, &id), ACCEPTED_HELD, "fixture: the drawer holds the accepted values");
    assert_all_corrections_refused(&estate, &id, State::Accepted, ACCEPTED_HELD);
}

#[test]
fn correction_on_an_accepted_drawer_is_refused_with_another_value() {
    let estate = make_estate();
    let id = accepted_drawer(&estate);
    assert_eq!(state_of(&estate, &id), State::Accepted, "fixture: the drawer is accepted");
    assert_eq!(axis_values_of(&estate, &id), ACCEPTED_HELD, "fixture: the drawer holds the accepted values");
    assert_all_corrections_refused(&estate, &id, State::Accepted, ACCEPTED_ANOTHER);
}

#[test]
fn correction_on_a_withdrawn_drawer_is_refused_with_the_agreed_text() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "withdrawn target", "study");
    estate.withdraw(&drawer.id, Some("test"), 1_700_000_002).unwrap();
    assert_eq!(state_of(&estate, &drawer.id), State::Withdrawn, "fixture: the drawer is withdrawn");
    assert_eq!(axis_values_of(&estate, &drawer.id), CAPTURE_HELD, "fixture: the drawer holds the capture defaults");
    // The held sensitivity (Normal), then other exportability (Public), then
    // other trust (Derived), in the same order as the Swift twin.
    assert_correction_refused(
        &estate,
        &drawer.id,
        State::Withdrawn,
        "sensitivity (held value)",
        MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal),
    );
    assert_correction_refused(
        &estate,
        &drawer.id,
        State::Withdrawn,
        "exportability (another value)",
        MutationKind::CorrectExportability(AdjectiveExportability::Public),
    );
    assert_correction_refused(
        &estate,
        &drawer.id,
        State::Withdrawn,
        "trust (another value)",
        MutationKind::CorrectTrust(Trust::Derived),
    );
}
