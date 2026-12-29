// codechi:test zut
//! The subject trio's entity defaults, store round-trip, setter and length contract.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT;

use super::support::*;

// ---------------------------------------------------------------------------
// Entity defaults and constructor
// ---------------------------------------------------------------------------

#[test]
fn drawer_subject_fields_default_none() {
    let d = sample_drawer(&make_id());
    assert!(d.subject.is_none());
    assert!(d.subject_pipeline_version.is_none());
    assert!(d.subject_at.is_none());
}

// ---------------------------------------------------------------------------
// Store round-trip
// ---------------------------------------------------------------------------

#[test]
fn fresh_row_reads_none_subject() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).expect("add");
    let d = get(&store, &id);
    assert!(d.subject.is_none());
    assert!(d.subject_pipeline_version.is_none());
    assert!(d.subject_at.is_none());
}

#[test]
fn capture_time_subject_round_trips() {
    // The subject is carried at capture: the row map must carry it on insert,
    // not only via the setter.
    let store = new_store();
    let id = make_id();
    let mut d = sample_drawer(&id);
    d.subject = Some("Commute: switch to monthly transit pass.".to_string());
    d.subject_pipeline_version = Some(AI_V1.to_string());
    d.subject_at = Some(NOW);
    store.add_drawer(&d, NOW).expect("add");
    let loaded = get(&store, &id);
    assert_eq!(
        loaded.subject.as_deref(),
        Some("Commute: switch to monthly transit pass.")
    );
    assert_eq!(loaded.subject_pipeline_version.as_deref(), Some(AI_V1));
    assert_eq!(loaded.subject_at, Some(NOW));
}

#[test]
fn set_subject_populates_all_three_atomically() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).expect("add");

    let updated = store
        .set_subject_representation(&id, SAMPLE_SUBJECT, AI_V1, NOW + 200, TEST_ACTOR, None)
        .expect("set subject");
    assert_eq!(updated, 1);

    let d = get(&store, &id);
    assert_eq!(d.subject.as_deref(), Some(SAMPLE_SUBJECT));
    assert_eq!(d.subject_pipeline_version.as_deref(), Some(AI_V1));
    assert_eq!(d.subject_at, Some(NOW + 200));
}

#[test]
fn set_subject_replaces_prior() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).expect("add");
    store
        .set_subject_representation(&id, "First subject line.", AI_V1, NOW + 200, TEST_ACTOR, None)
        .expect("first set");
    store
        .set_subject_representation(&id, "Second subject line, regenerated.", MINILLM_V1, NOW + 300, TEST_ACTOR, None)
        .expect("second set");
    let d = get(&store, &id);
    assert_eq!(d.subject.as_deref(), Some("Second subject line, regenerated."));
    assert_eq!(d.subject_pipeline_version.as_deref(), Some(MINILLM_V1));
    assert_eq!(d.subject_at, Some(NOW + 300));
}

#[test]
fn set_subject_unknown_id_updates_zero_rows() {
    let store = new_store();
    let updated = store
        .set_subject_representation(
            "99999999-9999-4999-8999-999999999999",
            "x-marks-the-spot subject",
            AI_V1,
            NOW + 200,
            TEST_ACTOR,
            None,
        )
        .expect("set subject on unknown id");
    assert_eq!(updated, 0);
}

#[test]
fn length_contract_enforced_at_boundary() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).expect("add");

    let oversize = "x".repeat(SUBJECT_LENGTH_CONTRACT + 1);
    let err = store.set_subject_representation(&id, &oversize, AI_V1, NOW + 200, TEST_ACTOR, None);
    assert!(err.is_err(), "oversize subject must be rejected");

    // Exactly at the contract: accepted.
    let exact = "y".repeat(SUBJECT_LENGTH_CONTRACT);
    let updated = store
        .set_subject_representation(&id, &exact, AI_V1, NOW + 201, TEST_ACTOR, None)
        .expect("exact-length subject accepted");
    assert_eq!(updated, 1);
}
