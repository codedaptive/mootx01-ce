// codechi:test rit
//! Blob round-trip, the audit log, observer notifications and the schema version after open.

use super::*;

#[test]
fn blob_store_roundtrip() {
    let s = make_storage();
    let blobs = s.blob_store();
    let bytes: Vec<u8> = (0..256).map(|i| i as u8).collect();
    blobs.put("blob-1", &bytes).unwrap();
    let fetched = blobs.get("blob-1").unwrap();
    assert_eq!(fetched, Some(bytes));
    assert!(blobs.exists("blob-1").unwrap());
    assert_eq!(blobs.size("blob-1").unwrap(), Some(256));
    blobs.delete("blob-1").unwrap();
    assert!(!blobs.exists("blob-1").unwrap());
}

#[test]
fn audit_log_idempotent_on_duplicate_event() {
    let s = make_storage();
    let log = s.audit_log();
    let estate = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let hlc = HLC {
        physical_time: 1_000,
        logical_count: 0,
        node_id: 1,
    };
    let event = AuditEvent {
        event_id,
        estate_uuid: estate,
        row_id,
        hlc,
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0x01,
        after_operational: 0x02,
        after_provenance: 0x03,
        before_lattice_anchor: None,
        after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    };
    log.append(event.clone()).unwrap();
    log.append(event.clone()).unwrap(); // duplicate, must be a no-op
    log.append(event).unwrap();
    assert_eq!(log.count().unwrap(), 1);
}

#[test]
fn audit_log_iterate_orders_by_hlc() {
    let s = make_storage();
    let log = s.audit_log();
    let estate = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    for t in [3i64, 1, 2] {
        log.append(AuditEvent {
            event_id: Uuid::new_v4(),
            estate_uuid: estate,
            row_id,
            hlc: HLC {
                physical_time: t,
                logical_count: 0,
                node_id: 1,
            },
            verb: "capture".into(),
            before_adjective: None,
            before_operational: None,
            before_provenance: None,
            after_adjective: 0,
            after_operational: 0,
            after_provenance: 0,
            before_lattice_anchor: None,
            after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
            actor: "test".into(),
            reason: None,
        })
        .unwrap();
    }
    let events = log.iterate(None, None, 10).unwrap();
    let physicals: Vec<i64> = events.iter().map(|e| e.hlc.physical_time).collect();
    assert_eq!(physicals, vec![1, 2, 3]);
}

#[test]
fn observer_fires_on_insert() {
    let s = make_storage();
    let observer = s.observer();
    let mut events = BTreeSet::new();
    events.insert(StorageEvent::Insert);
    let rx = observer.observe("drawers", events).unwrap();

    let rows = s.row_store();
    rows.insert("drawers", drawer_row(Uuid::new_v4(), "watched", 0, 1))
        .unwrap();

    let change = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("observer should have received the insert");
    assert_eq!(change.table, "drawers");
    assert_eq!(change.event, StorageEvent::Insert);
}

#[test]
fn observer_filters_by_event_type() {
    let s = make_storage();
    let observer = s.observer();
    let mut events = BTreeSet::new();
    events.insert(StorageEvent::Delete);
    let rx = observer.observe("drawers", events).unwrap();

    let rows = s.row_store();
    let id = Uuid::new_v4();
    rows.insert("drawers", drawer_row(id, "to-delete", 0, 1))
        .unwrap();
    // Insert should not appear in delete-only stream.
    assert_eq!(rx.try_recv().err(), Some(TryRecvError::Empty));

    rows.delete(
        "drawers",
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Uuid(id)),
    )
    .unwrap();

    let change = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("observer should have received the delete");
    assert_eq!(change.event, StorageEvent::Delete);
}

#[test]
fn schema_version_starts_at_one_after_open() {
    let s = make_storage();
    assert_eq!(s.current_schema_version().unwrap(), 1);
}
