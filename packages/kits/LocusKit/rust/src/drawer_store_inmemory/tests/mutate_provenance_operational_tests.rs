// codechi:test zit
//! `mutate_provenance` and `mutate_operational`: each writes its audit row.
use super::*;

// -----------------------------------------------------------------
// Mutation paths
// -----------------------------------------------------------------

#[test]
fn mutate_provenance_writes_provenance_audit_row() {
    let store = open_store();
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    // source_type=2 | channel=1 | confidence=16 — all gate-legal.
    let prov: i64 = 0x10000042;
    store
        .mutate_provenance(
            "11111111-1111-4111-8111-111111111111",
            prov,
            "alice",
            Some("test"),
            NOW + 1,
        )
        .unwrap();
    assert_eq!(
        store
            .get_drawer("11111111-1111-4111-8111-111111111111")
            .unwrap()
            .unwrap()
            .provenance,
        prov
    );
    // Gate appended one event carrying the provenance write.
    let row = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let events = store.storage().audit_log().events_for_row(row).unwrap();
    assert_eq!(events.len(), 2); // capture + provenance mutation
    assert_eq!(events[1].after_provenance, prov);
}

#[test]
fn mutate_operational_writes_audit() {
    let store = open_store();
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    store
        .mutate_operational(
            "11111111-1111-4111-8111-111111111111",
            0x100,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap();
    // sample_drawer has operational_bitmap = 0, so the capture event records
    // bit 27 = 0 (read from the struct's operational_bitmap = 0). Bits 27-30 are
    // declared vocabulary slots, and drawer_values does not OR in bit 27 at persist
    // time. mutate_operational with 0x100 applies the new value through the gate
    // using all declared slots; prior bit 27 = 0 is written back. Result: 0x100.
    let stored = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap()
        .operational_bitmap;
    assert_eq!(stored, 0x100);
    // Gate appended one event carrying the operational write.
    let row = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let events = store.storage().audit_log().events_for_row(row).unwrap();
    assert_eq!(events.len(), 2); // capture + operational mutation
    // Bits 27-30 are declared vocabulary slots, so the audit event records
    // their value too. The struct and the mutation both have bit 27 = 0, so
    // the audit event reflects 0x100.
    assert_eq!(events[1].after_operational, 0x100);
}
