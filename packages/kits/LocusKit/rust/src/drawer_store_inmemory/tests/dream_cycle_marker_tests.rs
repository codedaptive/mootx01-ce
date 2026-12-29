// codechi:test rit
//! Dream-cycle audit markers: the shared session bracket and the verb check.
use super::*;

/// Dream brackets share a session id on the estate anchor row,
/// start before end under HLC ordering.
#[test]
fn dream_brackets_share_session() {
    let estate_uuid = Uuid::new_v4();
    let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();

    store
        .append_dream_cycle_marker("dreamStart", "cycle-7", NOW + 1_000)
        .unwrap();
    store
        .append_dream_cycle_marker("dreamEnd", "cycle-7", NOW + 61_000)
        .unwrap();

    // Query by the store's own estate uuid (the anchor the marker used)
    // rather than re-deriving it from the fixture value.
    let events = store
        .audit_events_for_row(&store.estate_uuid.to_string())
        .unwrap();
    let brackets: Vec<_> = events
        .iter()
        .filter(|e| e.reason.as_deref() == Some("session=cycle-7"))
        .collect();
    assert_eq!(brackets.len(), 2);
    assert_eq!(brackets[0].verb, "dreamStart");
    assert_eq!(brackets[1].verb, "dreamEnd");
    assert!(brackets.iter().all(|e| e.actor == "dreaming_daemon"));
    assert!(brackets[0].hlc.physical_time < brackets[1].hlc.physical_time);
}

/// The dream-marker write path cannot write an arbitrary verb — this is the store-layer
/// boundary shared by SQLite, in-memory, and Postgres, and it must
/// reject before ever touching the audit log.
#[test]
fn dream_cycle_marker_rejects_arbitrary_verb() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();

    let err = store
        .append_dream_cycle_marker("dreamHijacked", "cycle-evil", NOW + 1_000)
        .unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(ref msg) if msg.contains("dreamHijacked")),
        "expected InvalidContent naming the rejected verb, got: {err:?}"
    );

    // The rejected write must not have landed anything on the estate
    // anchor row — a rejected verb is a rejected write, not a
    // silently-substituted one.
    let events = store
        .audit_events_for_row(&store.estate_uuid.to_string())
        .unwrap();
    assert!(events.iter().all(|e| e.verb != "dreamHijacked"));
}

/// Every currently-defined dream-cycle verb is accepted by the validator; the
/// validator must not be a false-positive trap.
#[test]
fn dream_cycle_marker_accepts_every_defined_verb() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    for verb in crate::estate_verbs::audit_verbs::DREAM_CYCLE {
        store
            .append_dream_cycle_marker(verb, "cycle-defined", NOW + 1_000)
            .unwrap_or_else(|e| panic!("defined verb {verb:?} was rejected: {e:?}"));
    }
    let events = store
        .audit_events_for_row(&store.estate_uuid.to_string())
        .unwrap();
    let written: Vec<&str> = events
        .iter()
        .filter(|e| e.reason.as_deref() == Some("session=cycle-defined"))
        .map(|e| e.verb.as_str())
        .collect();
    assert_eq!(written.len(), crate::estate_verbs::audit_verbs::DREAM_CYCLE.len());
}
