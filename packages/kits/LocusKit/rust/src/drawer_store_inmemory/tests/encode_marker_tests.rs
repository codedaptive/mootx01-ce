// codechi:test rit
//! The encode-completion audit marker.
use super::*;

// ── Audit markers ────────────────────────────────────────────────────

/// The encode-completion marker seals verb/actor/reason on the
/// anchor row with before == after bitmaps (informational, no gate).
#[test]
fn encode_marker_seals_event() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    let id = tid("marker-a2");
    let mut d = Drawer::new(
        &id,
        "Marker test content: one drawer standing in for a drain unit.",
        "test-parent",
        "bilby",
        NOW,
        "test-v1",
    );
    d.udc_code = "001".to_string();
    store.add_drawer(&d, NOW).unwrap();
    let before = store.audit_events_for_row(&id).unwrap().len();

    store
        .append_encode_complete_marker(&id, 37, "unit-abc", NOW + 100)
        .unwrap();

    let events = store.audit_events_for_row(&id).unwrap();
    assert_eq!(events.len(), before + 1);
    let marker = events.last().unwrap();
    assert_eq!(marker.verb, ENCODE_COMPLETE_VERB);
    assert_eq!(marker.actor, ENCODE_WORKER_ACTOR);
    assert_eq!(marker.reason.as_deref(), Some("session=unit-abc rows=37"));
    assert_eq!(marker.before_bitmaps, Some(marker.after_bitmaps));
}

/// An absent drawer row is a silent no-op — the row may be expunged
/// between encode completion and the marker write, and a marker must
/// never fail the drain worker.
#[test]
fn encode_marker_absent_row_no_op() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    let ghost = Uuid::new_v4().to_string();
    store
        .append_encode_complete_marker(&ghost, 1, "unit-x", NOW + 100)
        .unwrap();
    assert!(store.audit_events_for_row(&ghost).unwrap().is_empty());
}

/// An empty session id is refused — the marker's whole purpose is
/// the session bracket.
#[test]
fn encode_marker_empty_session_refused() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    let id = tid("marker-a2-empty");
    let mut d = Drawer::new(&id, "content", "test-parent", "bilby", NOW, "test-v1");
    d.udc_code = "001".to_string();
    store.add_drawer(&d, NOW).unwrap();
    assert!(store
        .append_encode_complete_marker(&id, 1, "", NOW + 100)
        .is_err());
}
