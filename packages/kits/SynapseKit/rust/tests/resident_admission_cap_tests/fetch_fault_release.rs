// codechi:test rit
//! A reserved build whose full fetch fails or finds no rows releases its charge.

use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour (i): a reserved build that caches nothing releases
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn build_whose_fetch_fails_releases_its_charge() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let (store, storage) = fault_store_on_ledger(ledger);

    // Count and sample succeed, so the build reserves; the full fetch fails.
    storage.fault_next_full_fetch(FetchFault::Failing);
    assert!(store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 3, FloatMetric::Cosine)
        .is_err());
    assert!(!store.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), 0, "a failed build credits its charge back");

    // The released cap admits the next build in full.
    query(&store);
    assert!(store.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);
}

#[test]
fn build_whose_fetch_finds_no_rows_releases_its_charge() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let (store, storage) = fault_store_on_ledger(ledger);

    // The rows vanish between the count and the full fetch: no index is
    // cached and the table scan answers.
    storage.fault_next_full_fetch(FetchFault::Empty);
    let results = query(&store);
    assert_eq!(results[0].item_id, "near");
    assert!(!store.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), 0, "an empty build credits its charge back");
}
