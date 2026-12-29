// codechi:test zit
//! Case 4: a source drawer missing from the estate gives a null anchor, not an error.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;
use uuid::Uuid;

use super::support::{NOW, ACTOR, open_inmemory};

// ---------------------------------------------------------------------------
// Case 4: Anchor drawer absent — InMemory
// ---------------------------------------------------------------------------

/// Case 4 — the anchor drawer is absent: `source_drawer_id` names a drawer
/// id not present in the estate. The retirement must succeed (graceful
/// fallback to null anchor) rather than returning an error. Both anchor
/// halves must be 0, matching the null-anchor fallback branch.
#[test]
fn test_case4_absent_source_drawer() {
    let store = open_inmemory();
    let fact_id = "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee";
    let absent_drawer_id = Uuid::new_v4().to_string(); // never inserted
    let fact = KGFact::new(
        fact_id.to_string(),
        "absent-drawer-subject".to_string(),
        "is_about".to_string(),
        "absent-drawer-object".to_string(),
        absent_drawer_id,
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();

    // Must succeed: absent drawer falls back to null anchor.
    store
        .withdraw_kg_fact(fact_id, ACTOR, None, NOW + 1)
        .expect("withdraw_kg_fact must succeed when source drawer is absent");

    let events = store.audit_events_for_row(fact_id).unwrap();
    assert_eq!(
        events.len(), 1,
        "exactly one audit event must be written (absent source drawer)"
    );
    let event = events.first().unwrap();
    // Absent drawer → null anchor fallback.
    assert_eq!(
        event.after_lattice_anchor.udc_code, 0,
        "after_lattice_anchor.udc_code must be 0 (absent drawer fallback to null anchor)"
    );
    assert_eq!(
        event.after_lattice_anchor.qid_pointer, 0,
        "after_lattice_anchor.qid_pointer must be 0 (absent drawer fallback to null anchor)"
    );
}
