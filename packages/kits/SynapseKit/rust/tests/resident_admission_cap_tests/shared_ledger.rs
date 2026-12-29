// codechi:test rit
//! A shared ledger: a second store refused while one index fits, admitted after the
//! first is dropped; dropped stores release; rebuild cycles do not leak.

use super::*;

#[test]
fn second_store_refused_when_shared_cap_fits_one_index() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let first = store_on_ledger(ledger);
    let second = store_on_ledger(ledger);
    add_floats(&first, &corpus(), MODEL);
    add_floats(&second, &corpus(), MODEL);

    query(&first);
    assert!(first.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);

    let results = query(&second);
    assert!(!second.float_index_resident(MODEL), "the shared cap holds one index only");
    assert_eq!(second.admission_refusal_count(), 1);
    assert_eq!(ledger.refusal_count(), 1);
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);
    // The scan path still ranks the nearest item first.
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].item_id, "near");
}

#[test]
fn second_store_admits_after_first_index_dropped() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let first = store_on_ledger(ledger);
    let second = store_on_ledger(ledger);
    add_floats(&first, &corpus(), MODEL);
    add_floats(&second, &corpus(), MODEL);

    query(&first);
    query(&second);
    assert!(!second.float_index_resident(MODEL));

    first.evict_float_indices();
    assert_eq!(ledger.reserved_bytes(), 0, "eviction credits the charge back");

    query(&second);
    assert!(second.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);
}

#[test]
fn dropped_store_releases_its_charges() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let store = store_on_ledger(ledger);
    add_floats(&store, &corpus(), MODEL);
    query(&store);
    assert!(store.float_index_resident(MODEL));
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);

    drop(store);
    assert_eq!(ledger.reserved_bytes(), 0, "Drop credits every charge back");

    // The freed cap admits a new store's index.
    let next = store_on_ledger(ledger);
    add_floats(&next, &corpus(), MODEL);
    query(&next);
    assert!(next.float_index_resident(MODEL));
}

#[test]
fn invalidate_rebuild_cycles_do_not_leak() {
    let ledger = private_ledger(ResidentIndexBudget::Bytes(ONE_INDEX_BYTES));
    let store = store_on_ledger(ledger);
    add_floats(&store, &corpus(), MODEL);

    for _ in 0..5 {
        query(&store);
        assert!(store.float_index_resident(MODEL));
        assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);

        // A delete invalidates the model's index; its charge goes with it.
        store.delete_vector("far", MODEL).expect("delete_vector");
        assert!(!store.float_index_resident(MODEL));
        assert_eq!(ledger.reserved_bytes(), 0);

        add_floats(&store, &[("far", vec![-1.0_f32, -1.0])], MODEL);
    }
    query(&store);
    assert_eq!(ledger.reserved_bytes(), ONE_INDEX_BYTES);
    assert_eq!(store.admission_refusal_count(), 0);
    assert_eq!(ledger.refusal_count(), 0);
}
