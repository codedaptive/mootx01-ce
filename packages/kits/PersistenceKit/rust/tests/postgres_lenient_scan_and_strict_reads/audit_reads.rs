// codechi:test rit
//! Audit and schema-version reads raise instead of panicking on an unreadable value.

use persistence_kit::audit_log::AuditEvent;
use persistence_kit::Storage;
use substrate_types::hlc::HLC;
use uuid::Uuid;
use super::support::*;

/// A stored HLC component outside 32 bits raises; it never wraps.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_audit_hlc_component_outside_32_bits_raises() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    storage.audit_log().append(audit_event(Uuid::new_v4())).expect("append");
    client
        .batch_execute(&format!("UPDATE \"{ns}\"._storagekit_audit SET logical_count = 2147483648"))
        .expect("widen logical_count");
    assert_corrupt(
        storage.audit_log().iterate(None, None, 10),
        "_storagekit_audit",
        "logical_count",
        "audit logical_count 2^31",
    );
}

/// The covered-row-ids read over a retyped `row_id` fails with an error and
/// never panics. Live, the driver refuses to bind the text IN list into the
/// now-BYTEA parameter (`error serializing parameter 0`), so the statement
/// never returns a cell: the cell read itself (`read_cell` on `row_id`) cannot
/// be reached this way, as no matching row can carry a value that is not text.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_audit_covered_row_ids_raise_instead_of_panicking() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    let row = Uuid::new_v4();
    storage.audit_log().append(audit_event(row)).expect("append");
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{ns}\"._storagekit_audit ALTER COLUMN row_id TYPE bytea USING convert_to(row_id, 'UTF8')"
        ))
        .expect("retype row_id");
    let result = storage.audit_log().row_ids_with_audit_verbs(&[row], &["capture"]);
    assert!(result.is_err(), "covered row ids over an unreadable row_id must fail: {result:?}");
    eprintln!("audit covered row ids: {:?}", result.err());
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_audit_read_raises_instead_of_panicking() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    storage
        .audit_log()
        .append(AuditEvent {
            event_id: Uuid::new_v4(),
            estate_uuid: Uuid::new_v4(),
            row_id: Uuid::new_v4(),
            hlc: HLC { physical_time: 1_000, logical_count: 0, node_id: 1 },
            verb: "capture".into(),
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
            actor: "test".into(),
            reason: None,
        })
        .expect("append");
    // The verb column read as BYTEA does not decode as TEXT.
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{ns}\"._storagekit_audit ALTER COLUMN verb TYPE bytea USING convert_to(verb, 'UTF8')"
        ))
        .expect("retype verb");
    assert_corrupt(storage.audit_log().iterate(None, None, 10), "_storagekit_audit", "verb", "audit iterate");
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_schema_version_read_in_rename_raises_instead_of_panicking() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    // The meta value column read as BYTEA does not decode as TEXT.
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{ns}\"._storagekit_meta ALTER COLUMN value TYPE bytea USING convert_to(value, 'UTF8')"
        ))
        .expect("retype value");
    assert_corrupt(
        storage.rename_schema_kit("PostgresLenientScan", "PostgresLenientScanRenamed"),
        "_storagekit_meta",
        "value",
        "rename ledger version",
    );
}
