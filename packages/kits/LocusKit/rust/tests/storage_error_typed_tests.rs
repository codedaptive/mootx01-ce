// codechi:test rit
use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::node_store::NodeStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::{Storage, StorageError};
use uuid::Uuid;

fn store_with_query_fault(table: &str) -> (InMemoryDrawerStore, FaultCell) {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let fault = FaultCell::for_table(table);
    let storage = Arc::new(FaultingStorage::new(base, fault.clone()));
    let store = InMemoryDrawerStore::with_dyn_storage(storage, 1_700_000_000_000, None)
        .expect("open the in-memory store before arming the fault");
    (store, fault)
}

#[test]
fn drawer_ids_preserves_typed_storage_errors() {
    let cases = [
        (
            "busy",
            StorageError::TransactionConflict { detail: "busy".into() },
            LocusKitError::Storage(StorageError::TransactionConflict { detail: "busy".into() }),
        ),
        (
            "unavailable",
            StorageError::BackendUnavailable { reason: "unavailable".into() },
            LocusKitError::Storage(StorageError::BackendUnavailable { reason: "unavailable".into() }),
        ),
    ];
    for (name, injected, expected) in cases {
        let (store, fault) = store_with_query_fault("drawers");
        fault.arm(injected);
        let actual = store.drawer_ids();
        assert_eq!(actual, Err(expected), "{name}");
    }
}

#[test]
fn node_root_preserves_typed_storage_error() {
    let (store, fault) = store_with_query_fault("nodes");
    let nodes = NodeStore::new(store.storage().expect("store has storage"), None);
    fault.arm(StorageError::BackendUnavailable { reason: "unavailable".into() });
    assert_eq!(
        nodes.root_node().err(),
        Some(LocusKitError::Storage(StorageError::BackendUnavailable { reason: "unavailable".into() })),
        "node store must preserve the backend error"
    );
}
