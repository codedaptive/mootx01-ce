//! Blob and audit fixtures.

use persistence_kit::AuditEvent;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::{Factory, test_schema};

pub(super) fn blob_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    let blobs = storage.blob_store();

    let payload: Vec<u8> = vec![0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE];
    blobs.put("test/binary", &payload).unwrap();
    assert_eq!(
        blobs.get("test/binary").unwrap(),
        Some(payload),
        "{backend}: blob round-trip"
    );
    assert!(
        blobs.exists("test/binary").unwrap(),
        "{backend}: blob exists after put"
    );
    assert_eq!(
        blobs.size("test/binary").unwrap(),
        Some(8),
        "{backend}: blob size"
    );
    blobs.delete("test/binary").unwrap();
    assert!(
        !blobs.exists("test/binary").unwrap(),
        "{backend}: blob gone after delete"
    );
    assert_eq!(
        blobs.get("nonexistent").unwrap(),
        None,
        "{backend}: missing blob returns None"
    );

    storage.close().unwrap();
}

pub(super) fn audit_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");
    let log = storage.audit_log();

    let estate = Uuid::new_v4();
    let row_a = Uuid::new_v4();
    let row_b = Uuid::new_v4();

    let mut events = Vec::new();
    for i in 0..5i64 {
        let row_id = if i % 2 == 0 { row_a } else { row_b };
        events.push(AuditEvent {
            event_id: Uuid::new_v4(),
            estate_uuid: estate,
            row_id,
            hlc: HLC {
                physical_time: 1_700_000_000 + i,
                logical_count: 0,
                node_id: 1,
            },
            verb: "capture".into(),
            before_adjective: None,
            before_operational: None,
            before_provenance: None,
            after_adjective: i,
            after_operational: 0,
            after_provenance: 0,
            before_lattice_anchor: None,
            after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0,
            actor: "test".into(),
            reason: None,
        });
    }

    log.append_batch(events.clone()).unwrap();
    assert_eq!(
        log.count().unwrap(),
        5,
        "{backend}: audit count after batch"
    );

    // Idempotence on (event_id, hlc).
    log.append_batch(events).unwrap();
    assert_eq!(
        log.count().unwrap(),
        5,
        "{backend}: audit idempotent on (event_id, hlc)"
    );

    let row_a_events = log.events_for_row(row_a).unwrap();
    assert_eq!(
        row_a_events.len(),
        3,
        "{backend}: rowA has 3 events (i=0,2,4)"
    );
    for w in row_a_events.windows(2) {
        assert!(
            w[0].hlc.physical_time < w[1].hlc.physical_time,
            "{backend}: events ordered by HLC"
        );
    }

    let mid = HLC {
        physical_time: 1_700_000_002,
        logical_count: 0,
        node_id: 1,
    };
    let after = log.iterate(Some(mid), None, 100).unwrap();
    assert_eq!(
        after.len(),
        2,
        "{backend}: iterate after HLC=2 → events 3,4"
    );

    storage.close().unwrap();
}
