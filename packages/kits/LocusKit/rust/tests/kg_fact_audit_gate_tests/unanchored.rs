// codechi:test zit
//! Case 3 on both backends: an empty source drawer id gives a null anchor.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, ACTOR, open_inmemory, TempDb, open_sqlite};

// ---------------------------------------------------------------------------
// Case 3: UNANCHORED — InMemory
// ---------------------------------------------------------------------------

/// Case 3A — InMemory: a fact with an empty source_drawer_id takes the
/// null-anchor branch; the audit event must carry udc_code 0 and
/// qid_pointer 0. The retirement must succeed (null anchors are valid).
#[test]
fn test_case3a_inmemory_unanchored() {
    let store = open_inmemory();
    let fact_id = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";
    let fact = KGFact::new(
        fact_id.to_string(),
        "unanchored-subject".to_string(),
        "is_about".to_string(),
        "unanchored-object".to_string(),
        "".to_string(), // empty → null anchor
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();
    store
        .withdraw_kg_fact(fact_id, ACTOR, None, NOW + 1)
        .expect("withdraw_kg_fact must succeed for an unanchored fact");

    let events = store.audit_events_for_row(fact_id).unwrap();
    assert_eq!(
        events.len(), 1,
        "exactly one audit event must be written (unanchored fact)"
    );
    let event = events.first().unwrap();
    assert_eq!(
        event.after_lattice_anchor.udc_code, 0,
        "after_lattice_anchor.udc_code must be 0 (null anchor — empty source_drawer_id)"
    );
    assert_eq!(
        event.after_lattice_anchor.qid_pointer, 0,
        "after_lattice_anchor.qid_pointer must be 0 (null anchor — empty source_drawer_id)"
    );
}

// ---------------------------------------------------------------------------
// Case 3: UNANCHORED — SQLite
// ---------------------------------------------------------------------------

/// Case 3B — SQLite: same null-anchor assertions as Case 3A, verifying
/// that the SQLite backend stores and retrieves the null anchor correctly.
#[test]
fn test_case3b_sqlite_unanchored() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let fact_id = "dddddddd-dddd-4ddd-8ddd-dddddddddddd";
    let fact = KGFact::new(
        fact_id.to_string(),
        "unanchored-subject-sqlite".to_string(),
        "is_about".to_string(),
        "unanchored-object-sqlite".to_string(),
        "".to_string(),
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();
    store
        .withdraw_kg_fact(fact_id, ACTOR, None, NOW + 1)
        .expect("withdraw_kg_fact must succeed for an unanchored fact (SQLite)");

    let events = store.audit_events_for_row(fact_id).unwrap();
    assert_eq!(
        events.len(), 1,
        "exactly one audit event must be written (unanchored fact, SQLite)"
    );
    let event = events.first().unwrap();
    assert_eq!(
        event.after_lattice_anchor.udc_code, 0,
        "after_lattice_anchor.udc_code must be 0 (null anchor — empty source_drawer_id, SQLite)"
    );
    assert_eq!(
        event.after_lattice_anchor.qid_pointer, 0,
        "after_lattice_anchor.qid_pointer must be 0 (null anchor — empty source_drawer_id, SQLite)"
    );
}
