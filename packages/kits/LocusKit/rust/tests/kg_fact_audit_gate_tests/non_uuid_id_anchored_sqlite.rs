// codechi:test rit
//! Case 1 on SQLite: a non-UUID fact id with an anchored source drawer.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;
use persistence_kit::row_key_derivation::deterministic_row_key;
use uuid::Uuid;

use super::support::{NOW, FACT_ID_NON_UUID, ACTOR, REASON, TempDb, open_sqlite, insert_anchored_drawer, assert_case1_event};

// ---------------------------------------------------------------------------
// Case 1: NON-UUID id, ANCHORED — SQLite
// ---------------------------------------------------------------------------

/// Case 1B — SQLite: same assertions as Case 1A, verifying that the
/// PersistenceKit SQLite backend durably stores the event and that the
/// SHA-256 row key and udc_qid anchor survive the SQLite round-trip.
#[test]
fn test_case1b_sqlite_non_uuid_id_anchored() {
    assert!(
        Uuid::parse_str(FACT_ID_NON_UUID).is_err(),
        "FACT_ID_NON_UUID must not be a valid UUID string — SHA-256 branch is the one under test"
    );

    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let drawer_id = Uuid::new_v4().to_string();
    insert_anchored_drawer(&store, &drawer_id);

    let fact = KGFact::new(
        FACT_ID_NON_UUID.to_string(),
        "gate-test-subject".to_string(),
        "is_about".to_string(),
        "gate-test-object".to_string(),
        drawer_id.clone(),
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();
    store
        .withdraw_kg_fact(FACT_ID_NON_UUID, ACTOR, Some(REASON), NOW + 1)
        .expect("withdraw_kg_fact must succeed for a valid active fact (Case 1B SQLite)");

    let row_uuid = deterministic_row_key(FACT_ID_NON_UUID);
    let events = store.audit_events_for_row(&row_uuid.to_string()).unwrap();
    assert_eq!(
        events.len(), 1,
        "exactly one audit event must be written (SQLite backend)"
    );
    assert_case1_event(events.first().unwrap());
}
