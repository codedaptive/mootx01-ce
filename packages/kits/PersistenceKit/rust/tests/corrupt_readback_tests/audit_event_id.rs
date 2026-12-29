// codechi:test rit
//! A corrupt audit `event_id` returns an error, not the nil UUID.

use crate::common;
use persistence_kit::{SchemaDeclaration, Storage, StorageError};
use common::ScratchDir;
use uuid::Uuid;

use super::support::{make_sqlite, raw_exec};

// ─────────────────────────────────────────────────────────────────────
// Audit UUID corruption
// ─────────────────────────────────────────────────────────────────────

#[test]
fn corrupt_audit_event_id_returns_error_not_nil_uuid() {
    use persistence_kit::{AuditEvent};
    use substrate_types::hlc::HLC;

    let scratch = ScratchDir::new("corrupt_audit");
    let path = scratch.file("estate.sqlite");

    let row_id = Uuid::new_v4();
    let estate_id = Uuid::new_v4();

    // Write a valid audit event.
    {
        let storage = make_sqlite(&path);
        storage.open(&SchemaDeclaration::new("audit-corrupt-test", 1, vec![])).expect("open");
        let al = Storage::audit_log(&storage);
        let event = AuditEvent {
            event_id: Uuid::new_v4(),
            hlc: HLC { physical_time: 1000, logical_count: 1, node_id: 1 },
            estate_uuid: estate_id,
            row_id,
            verb: "store".to_string(),
            before_adjective: None,
            before_operational: None,
            before_provenance: None,
            after_adjective: 1,
            after_operational: 2,
            after_provenance: 3,
            before_lattice_anchor: None,
            after_lattice_anchor: 0,
            before_lattice_qid: None,
            after_lattice_qid: 0,
            actor: "test".to_string(),
            reason: None,
        };
        al.append(event).expect("append");
    }

    // Corrupt the event_id.
    raw_exec(
        &path,
        "UPDATE \"_storagekit_audit\" SET \"event_id\" = 'BAD-UUID'",
    );

    // iterate must fail — not return an event with Uuid::nil().
    let storage = make_sqlite(&path);
    storage.open(&SchemaDeclaration::new("audit-corrupt-test", 1, vec![])).expect("open");
    let al = Storage::audit_log(&storage);
    let result = al.iterate(None, None, 100);
    assert!(
        result.is_err(),
        "expected Err but got Ok with {} events",
        result.unwrap().len()
    );
    // Confirm it is a backend error (rusqlite InvalidColumnType) rather than
    // a silent success. The exact error variant is BackendError because
    // rusqlite wraps the InvalidColumnType before map_sql_err converts it.
    match result.unwrap_err() {
        StorageError::BackendError { .. } => { /* correct — rusqlite invalid column type */ }
        other => panic!("expected BackendError(rusqlite), got: {:?}", other),
    }
}
