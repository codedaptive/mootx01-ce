// codechi:test rit
//! The reindex-completion audit marker.
use super::*;

/// The reindex-completion marker seals verb/actor/reason on the
/// ESTATE anchor row with before == after bitmaps (informational).
#[test]
fn reindex_marker_seals_event_on_estate_row() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();

    store
        .append_reindex_complete_marker(512, "reindex-9", NOW + 5_000)
        .unwrap();

    let events = store
        .audit_events_for_row(&store.estate_uuid.to_string())
        .unwrap();
    let marker = events.last().unwrap();
    assert_eq!(marker.verb, "reindexComplete");
    assert_eq!(marker.actor, "reindex_worker");
    assert_eq!(marker.reason.as_deref(), Some("session=reindex-9 rows=512"));
    assert_eq!(marker.before_bitmaps, Some(marker.after_bitmaps));
}

/// An empty session id is refused, the same contract as the encode-completion marker.
#[test]
fn reindex_marker_empty_session_refused() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    assert!(store
        .append_reindex_complete_marker(1, "", NOW + 100)
        .is_err());
}
