// codechi:test rit
//! Audit-log reason round trips and chronological order on SQLite.

use persistence_kit::Storage;
use uuid::Uuid;
use persistence_kit::AuditEvent;
use substrate_types::hlc::HLC;
use super::support::*;

// ─────────────────────────────────────────────────────────────────────
// Audit-log reason round-trip tests for the SQLite backend.
// These tests verify that the nullable `reason` column persists and
// reads back through audit_log().append(…) → decode_audit(…) with fidelity.
// ─────────────────────────────────────────────────────────────────────

#[test]
fn sqlite_audit_reason_some_round_trips() {
    // A supplied reason must survive the INSERT → decode_audit path unchanged.
    let storage = make_sqlite_audit_storage();
    let log = storage.audit_log();
    let event = AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_000_000, logical_count: 0, node_id: 1 },
        verb: "expunge".into(),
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
        actor: "test-actor".into(),
        reason: Some("GDPR erasure request #42".into()),
    };
    log.append(event).unwrap();
    let events = log.iterate(None, None, 10).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        events[0].reason.as_deref(),
        Some("GDPR erasure request #42"),
        "reason should round-trip through SQLite audit storage"
    );
}

#[test]
fn sqlite_audit_reason_none_round_trips() {
    // A None reason must be stored as NULL and read back as None.
    let storage = make_sqlite_audit_storage();
    let log = storage.audit_log();
    let event = AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 2_000_000, logical_count: 0, node_id: 1 },
        verb: "mutate".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 4,
        after_operational: 5,
        after_provenance: 6,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "test-actor".into(),
        reason: None,
    };
    log.append(event).unwrap();
    let events = log.iterate(None, None, 10).unwrap();
    assert_eq!(events.len(), 1);
    assert!(
        events[0].reason.is_none(),
        "reason should be None when not supplied; got {:?}",
        events[0].reason
    );
}

// ─────────────────────────────────────────────────────────────────────
// Audit chronological ordering.
//
// Audit reads must return CHRONOLOGICAL (physical_time, logical_count,
// node_id) order. The packed `hlc` integer's field layout (node in the
// top byte, logical above physical) does not preserve that order, so a
// read keyed on the packed column mis-orders a same-millisecond burst
// (logical > 0) against a later write (logical 0).
// ─────────────────────────────────────────────────────────────────────

#[test]
fn sqlite_audit_same_millisecond_burst_orders_chronologically() {
    let storage = make_sqlite_audit_storage();
    let log = storage.audit_log();
    let row_id = Uuid::new_v4();
    // Node low byte 0xB1 (negative as i8) exercises the packed sign flip;
    // logical 1 at time T vs logical 0 at T+3 exercises the
    // logical-above-physical field-order defect.
    let burst = HLC { physical_time: 1_783_833_507_371, logical_count: 1, node_id: 0xB1 };
    let later = HLC { physical_time: 1_783_833_507_374, logical_count: 0, node_id: 0x08 };
    log.append(chrono_event(row_id, burst, "capture")).unwrap();
    log.append(chrono_event(row_id, later, "mutate")).unwrap();

    let all = log.iterate(None, None, 10).unwrap();
    let verbs: Vec<&str> = all.iter().map(|e| e.verb.as_str()).collect();
    assert_eq!(verbs, ["capture", "mutate"], "iterate must return chronological order");

    let for_row = log.iterate(None, Some(row_id), 10).unwrap();
    let row_verbs: Vec<&str> = for_row.iter().map(|e| e.verb.as_str()).collect();
    assert_eq!(row_verbs, ["capture", "mutate"], "per-row read must be chronological");

    // The cursor is exclusive and chronological: after the burst event,
    // only the later event remains.
    let tail = log.iterate(Some(burst), None, 10).unwrap();
    let tail_verbs: Vec<&str> = tail.iter().map(|e| e.verb.as_str()).collect();
    assert_eq!(tail_verbs, ["mutate"], "after-cursor must resume chronologically");
}
