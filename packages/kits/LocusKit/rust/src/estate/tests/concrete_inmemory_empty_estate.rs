// codechi:test zit
use crate::drawer_store::DrawerStore;

// -----------------------------------------------------------------
// Regression guard: concrete InMemoryDrawerStore (wrapping DrawerStoreCore)
// still returns correct results on an empty estate — empty is a valid
// result from a real store, distinct from "not implemented".
// Uses epoch 1_700_000_000 as the deterministic now parameter.
// -----------------------------------------------------------------

#[test]
fn concrete_inmemory_store_all_drawers_returns_empty_on_empty_estate() {
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let result = store.all_drawers().expect("all_drawers on empty InMemory store");
    assert!(result.is_empty(), "empty estate has no drawers");
}

#[test]
fn concrete_inmemory_store_all_tunnels_returns_empty_on_empty_estate() {
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let result = store.all_tunnels().expect("all_tunnels on empty InMemory store");
    assert!(result.is_empty(), "empty estate has no tunnels");
}

#[test]
fn concrete_inmemory_store_all_kg_facts_returns_empty_on_empty_estate() {
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let result = store.all_kg_facts().expect("all_kg_facts on empty InMemory store");
    assert!(result.is_empty(), "empty estate has no KG facts");
}

#[test]
fn concrete_inmemory_store_count_recall_traces_returns_zero_on_empty_estate() {
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let count = store
        .count_recall_traces()
        .expect("count_recall_traces on empty InMemory store");
    assert_eq!(count, 0, "empty estate has zero trace rows");
}

#[test]
fn concrete_inmemory_store_count_drawer_rows_returns_zero_on_empty_estate() {
    // An empty InMemory estate has no drawer rows: COUNT(*) must return 0.
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let count = store
        .count_drawer_rows()
        .expect("count_drawer_rows on empty InMemory store");
    assert_eq!(count, 0, "empty estate has zero drawer rows");
}

#[test]
fn concrete_inmemory_store_list_wings_returns_empty_on_empty_estate() {
    use crate::drawer_store_inmemory::InMemoryDrawerStore;
    let store = InMemoryDrawerStore::new(1_700_000_000, None).unwrap();
    let result = store.list_wings().expect("list_wings on empty InMemory store");
    assert!(result.is_empty(), "empty estate has no wings");
}

// -----------------------------------------------------------------
// End force-tests
// -----------------------------------------------------------------
