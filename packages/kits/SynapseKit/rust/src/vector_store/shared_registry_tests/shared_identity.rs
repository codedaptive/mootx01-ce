// codechi:test rit
//! Shared-registry tests: one store per storage, and release.

use super::*;

#[test]
fn two_openers_on_one_storage_get_the_same_store() {
    let storage = in_memory();
    let a = VectorStore::shared_for(Arc::clone(&storage), None).expect("first opener");
    let b = VectorStore::shared_for(Arc::clone(&storage), None).expect("second opener");
    assert!(Arc::ptr_eq(&a, &b), "one storage must have one store");
}

#[test]
fn two_storages_get_two_stores() {
    let a = VectorStore::shared_for(in_memory(), None).expect("store for storage a");
    let b = VectorStore::shared_for(in_memory(), None).expect("store for storage b");
    assert!(!Arc::ptr_eq(&a, &b), "distinct storages must not share a store");
}

#[test]
fn a_released_store_is_freed_and_its_entry_dropped() {
    // The registry is process-wide and other tests in this binary run on
    // other threads, so the bound is checked against a margin rather than an
    // exact count: 200 storages opened and released one at a time must not
    // leave 200 entries behind.
    let mut freed: Vec<Weak<VectorStore>> = Vec::new();
    let mut freed_storage: Vec<Weak<dyn Storage>> = Vec::new();
    for _ in 0..200 {
        let storage = in_memory();
        let store = VectorStore::shared_for(Arc::clone(&storage), None).expect("open");
        freed.push(Arc::downgrade(&store));
        freed_storage.push(Arc::downgrade(&storage));
    }
    assert!(freed.iter().all(|w| w.upgrade().is_none()), "the registry kept a store alive");
    assert!(freed_storage.iter().all(|w| w.upgrade().is_none()), "the registry kept a storage alive");

    assert!(
        VectorStore::shared_registry_entry_count() < 50,
        "registry grew with released stores: {} entries",
        VectorStore::shared_registry_entry_count()
    );
}

#[test]
fn a_retained_store_stays_its_storages_store_and_a_new_storage_gets_its_own() {
    // The store holds its storage, so the store keeps storage A alive after
    // the test drops its own reference to A.
    let storage_a = in_memory();
    let address_a = storage_address(&storage_a);
    let store_a = VectorStore::shared_for(Arc::clone(&storage_a), None).expect("open storage a");
    drop(storage_a);

    let storage_b = in_memory();
    let store_b = VectorStore::shared_for(Arc::clone(&storage_b), None).expect("open storage b");
    assert!(!Arc::ptr_eq(&store_a, &store_b), "a new storage was handed the retained store of another storage");
    assert_eq!(
        storage_address(&store_b.storage),
        storage_address(&storage_b),
        "the new storage's store is not bound to the new storage"
    );

    // Storage A, reached through its retained store, still resolves to store
    // A: the registry entry outlived the caller's storage reference.
    assert_eq!(storage_address(&store_a.storage), address_a);
    let again = VectorStore::shared_for(Arc::clone(&store_a.storage), None).expect("reopen storage a");
    assert!(Arc::ptr_eq(&again, &store_a));
}
