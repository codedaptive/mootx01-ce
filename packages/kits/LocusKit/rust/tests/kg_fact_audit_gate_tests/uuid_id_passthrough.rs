// codechi:test zit
//! Case 2: a UUID fact id passes through `deterministic_row_key` unchanged.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;
use uuid::Uuid;

use super::support::{NOW, ACTOR, open_inmemory};

/// A fact id that IS a valid UUID string — exercises the UUID passthrough
/// branch of `deterministic_row_key`.
const FACT_ID_UUID: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

// ---------------------------------------------------------------------------
// Case 2: UUID id (UUID passthrough) — InMemory
// ---------------------------------------------------------------------------

/// Case 2 — UUID id: when the fact's id IS a well-formed UUID string,
/// `deterministic_row_key` must return that UUID unchanged (UUID passthrough
/// branch, no SHA-256 derivation). The row_id in the audit event must equal
/// the original UUID's u128, not a re-derived value.
#[test]
fn test_case2_uuid_id_passthrough() {
    // Confirm the id IS a UUID — UUID passthrough branch is the one under test.
    let parsed_uuid = Uuid::parse_str(FACT_ID_UUID).expect("FACT_ID_UUID must be a valid UUID");

    let store = open_inmemory();
    let fact = KGFact::new(
        FACT_ID_UUID.to_string(),
        "uuid-passthrough-subject".to_string(),
        "is_about".to_string(),
        "uuid-passthrough-object".to_string(),
        "".to_string(),
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();
    store
        .withdraw_kg_fact(FACT_ID_UUID, ACTOR, None, NOW + 1)
        .expect("withdraw_kg_fact must succeed (Case 2)");

    let events = store.audit_events_for_row(FACT_ID_UUID).unwrap();
    assert_eq!(events.len(), 1, "exactly one audit event must be written (Case 2)");
    let event = events.first().unwrap();
    // UUID passthrough: row_id must equal the parsed UUID's u128, not a SHA-256 derivative.
    assert_eq!(
        event.row_id.0, parsed_uuid.as_u128(),
        "row_id must equal the original UUID unchanged (UUID passthrough branch)"
    );
}
