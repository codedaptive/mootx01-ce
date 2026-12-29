// codechi:test rit
//! Writes and iteration use the shared layout, across both ports.

use crate::common;
use common::TestDatabase;
use persistence_kit::{AuditEvent, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;
use super::support::*;
use super::support_cross_port::*;

/// This port writes the shared layout.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn writes_the_shared_layout() {
    let Some(db) = TestDatabase::from_env("writes_the_shared_layout") else {
        return;
    };
    let mut admin = raw(&db);
    let s = storage(&db);
    s.open(&schema()).unwrap();
    let event =cross_port_event(2);
    s.audit_log().append(event.clone()).unwrap();
    let columns: Vec<String> = audit_columns(&mut admin).into_iter().map(|(n, t)| format!("{n}:{t}")).collect();
    assert_eq!(
        columns,
        [
            "actor:text", "after_adjective:bigint", "after_lattice_anchor:bigint", "after_lattice_qid:bigint",
            "after_operational:bigint", "after_provenance:bigint", "before_adjective:bigint",
            "before_lattice_anchor:bigint", "before_lattice_qid:bigint", "before_operational:bigint",
            "before_provenance:bigint", "estate_uuid:text", "event_id:text", "hlc:bigint", "logical_count:bigint",
            "node_id:bigint", "physical_time:bigint", "reason:text", "row_id:text", "verb:text",
        ]
    );
    assert_eq!(
        audit_indexes(&mut admin),
        vec!["_storagekit_audit_chrono", "_storagekit_audit_pkey", "_storagekit_audit_row_chrono"],
    );
    // Ids are uppercase UUID text, as Swift's `uuidString` writes them.
    let row = admin
        .query_one(r#"SELECT "event_id", "row_id", "hlc", "physical_time" FROM "moot"."_storagekit_audit""#, &[])
        .unwrap();
    assert_eq!(row.get::<_, String>(0), event.event_id.to_string().to_uppercase());
    assert_eq!(row.get::<_, String>(1), event.row_id.to_string().to_uppercase());
    assert_eq!(row.get::<_, i64>(2), event.hlc.packed() as i64);
    assert_eq!(row.get::<_, i64>(3), event.hlc.physical_time);
    assert_eq!(fields(&s.audit_log().events_for_row(event.row_id).unwrap()), fields(&[event]));
    s.close().unwrap();
}

/// The cursor is exclusive and orders on the split columns: two events in
/// one millisecond sort by logical count, which the packed value does not
/// preserve (its node byte sits above the logical count).
#[test]
fn iterate_orders_on_the_split_hlc_columns() {
    let Some(db) = TestDatabase::from_env("iterate_orders_on_the_split_hlc_columns") else {
        return;
    };
    let s = storage(&db);
    s.open(&schema()).unwrap();
    let base = cross_port_event(1);
    let at = |logical: i32, node: i32| AuditEvent {
        event_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_760_000_000_500, logical_count: logical, node_id: node },
        verb: "store".into(),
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
        actor: "rust".into(),
        reason: None,
        ..base.clone()
    };
    let (first, second) = (at(1, 9), at(2, 1));
    s.audit_log().append(second.clone()).unwrap();
    s.audit_log().append(first.clone()).unwrap();
    assert_eq!(fields(&s.audit_log().iterate(None, None, 10).unwrap()), fields(&[first.clone(), second.clone()]));
    assert_eq!(fields(&s.audit_log().iterate(Some(first.hlc), None, 10).unwrap()), fields(&[second]));
    s.close().unwrap();
}

// ─── Cross-port: one database, the two ports in turn ────────────────────────

/// Rust's turn in the cross-port run. `PK_AUDIT_CROSS_URL` names the shared
/// database and `PK_AUDIT_CROSS_STEP` the step (1, 3 or 5): the estate must
/// hold exactly events 1..step-1, in HLC order and by row; then Rust appends
/// event `step` (step 5 only checks). Without the variables it does nothing.
#[test]
fn cross_port_audit_step() {
    let (Ok(url), Ok(step)) = (std::env::var("PK_AUDIT_CROSS_URL"), std::env::var("PK_AUDIT_CROSS_STEP")) else {
        eprintln!("cross_port_audit_step: skipped (run by scripts/pg-audit-cross-port.sh)");
        return;
    };
    let step: i64 = step.parse().expect("PK_AUDIT_CROSS_STEP is a number");
    assert!(step % 2 == 1, "Rust takes the odd steps, got {step}");
    let s = storage(&url);
    s.open(&schema()).expect("open the shared estate");
    let expected: Vec<AuditEvent> = (1..step).map(cross_port_event).collect();
    assert_eq!(fields(&s.audit_log().iterate(None, None, 100).unwrap()), fields(&expected), "step {step}: everything written so far");
    if let Some(first) = expected.first() {
        assert_eq!(fields(&s.audit_log().events_for_row(first.row_id).unwrap()), fields(&expected), "step {step}: by row");
        assert_eq!(fields(&s.audit_log().iterate(Some(first.hlc), None, 100).unwrap()), fields(&expected[1..]));
    }
    if step <= 4 {
        s.audit_log().append(cross_port_event(step)).unwrap();
    }
    s.close().unwrap();
}
