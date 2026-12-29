// codechi:test rit
//! Batch captures stamp with the caller's `now` and keep each row's capture date.

use locus_kit::drawer_store::DrawerStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

use super::support::{CAPTURE_DATE, NOW, assert_audit_at, assert_room_and_wing_at, frame, open};

/// The stored coverage row for a wing/room pair carries the call's `now`.
fn assert_coverage_at(store: &dyn DrawerStore, wing: &str, room: &str, now: i64) {
    let rows = store.storage().expect("storage must be available").row_store()
        .query(
            "container_fingerprints",
            Some(&StoragePredicate::all(vec![
                StoragePredicate::Eq(Column::new("container_fingerprints", "wing"), TypedValue::Text(wing.to_owned())),
                StoragePredicate::Eq(Column::new("container_fingerprints", "room"), TypedValue::Text(room.to_owned())),
            ])),
            &[], None, None,
        )
        .expect("coverage row read");
    assert_eq!(rows.len(), 1, "one coverage row for {wing}/{room}");
    assert_eq!(rows[0].get("updatedAt"), Some(&TypedValue::Timestamp(now)), "{wing}/{room}: coverage timestamp");
}

#[test]
fn capture_batch_uses_caller_now() {
    let (estate, store) = open();
    let mut subjected = frame("batch one", "Desk");
    subjected.subject = Some("Batch one".to_owned());
    let drawers = estate
        .capture_batch(vec![subjected, frame("batch two", "Shelf")], NOW)
        .expect("batch");

    assert_eq!(drawers.len(), 2);
    for drawer in &drawers {
        assert_eq!(drawer.filed_at, NOW, "{}: filed_at", drawer.id);
        assert_eq!(drawer.event_time, NOW, "{}: event_time falls back to now", drawer.id);
        let stored = estate.get_drawer(&drawer.id).expect("read").expect("stored drawer");
        assert_eq!(stored.filed_at, NOW, "{}: stored filed_at", drawer.id);
        assert_room_and_wing_at(&*store, &stored.parent_node_id, NOW);
        assert_audit_at(&estate, &drawer.id, NOW);
    }
    assert_eq!(drawers[0].subject_at, Some(NOW), "subject_at on the subjected row");
    for room in ["Desk", "Shelf"] {
        assert_coverage_at(&*store, "Study", room, NOW);
    }
}

#[test]
fn capture_batch_preserves_capture_date() {
    let (estate, store) = open();
    // The undated row comes first: the store writes rows in input order, and a
    // later capture date must not move the clock an earlier row's audit reads.
    let mut late = frame("batch dated", "Shelf");
    late.capture_date = Some(CAPTURE_DATE);
    late.subject = Some("Dated batch row".to_owned());
    let drawers = estate
        .capture_batch(vec![frame("batch undated", "Desk"), late], NOW)
        .expect("batch");
    let [undated, dated] = [&drawers[0], &drawers[1]];

    assert_eq!(undated.filed_at, NOW, "a row without a capture date uses the batch now");
    assert_eq!(undated.event_time, NOW, "its event time falls back to the batch now");
    assert_audit_at(&estate, &undated.id, NOW);

    assert_eq!(dated.filed_at, CAPTURE_DATE, "the row's capture date is its filed_at");
    assert_eq!(dated.event_time, CAPTURE_DATE, "its event time falls back to the capture date");
    assert_eq!(dated.subject_at, Some(CAPTURE_DATE), "its subject_at follows the capture date");
    assert_audit_at(&estate, &dated.id, CAPTURE_DATE);
    let stored = estate.get_drawer(&dated.id).expect("read").expect("stored drawer");
    assert_room_and_wing_at(&*store, &stored.parent_node_id, NOW);
    assert_coverage_at(&*store, "Study", "Shelf", NOW);
}
