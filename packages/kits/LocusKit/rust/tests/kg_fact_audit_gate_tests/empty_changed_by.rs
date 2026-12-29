// codechi:test zit
//! Validation: the input guard rejects an empty `changed_by`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, open_inmemory};

// ---------------------------------------------------------------------------
// Validation: empty changed_by
// ---------------------------------------------------------------------------

/// Input-validation test: passing an empty `changed_by` is rejected by the
/// pre-gate input guard before any transaction opens. No audit row is written
/// and the fact remains active (adjective_bitmap bits 0-5 == 0).
#[test]
fn test_validation_empty_changed_by_rejected() {
    let store = open_inmemory();
    let fact_id = "ffffffff-ffff-4fff-8fff-ffffffffffff";
    let fact = KGFact::new(
        fact_id.to_string(),
        "validation-subject".to_string(),
        "is_about".to_string(),
        "validation-object".to_string(),
        "".to_string(),
        NOW - 100,
    );
    store.add_kg_fact(&fact).unwrap();

    let err = store
        .withdraw_kg_fact(fact_id, "", None, NOW + 1)
        .expect_err("empty changed_by must be rejected");
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "error must be InvalidContent for empty changed_by, got: {err:?}"
    );

    // Fact state must remain unchanged (bits 0-5 = 0 = active).
    let loaded = store
        .get_kg_fact(fact_id)
        .unwrap()
        .expect("fact must still exist after a rejected withdrawal");
    assert_eq!(
        loaded.adjective_bitmap & 0x3F, 0,
        "adjective bits 0-5 must remain 0 (active) after a rejected withdrawal"
    );
}
