// codechi:test rit
use corpus_kit::{BasisStore, CorpusErasureStore, CorpusKitError};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, StorageError};
use std::sync::Arc;
use uuid::Uuid;

fn faulting_storage(table: &str) -> Arc<dyn Storage> {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let cell = FaultCell::for_table(table);
    cell.arm(StorageError::BackendUnavailable { reason: "injected".into() });
    Arc::new(FaultingStorage::new(base, cell))
}

#[test]
fn erasure_stamp_reports_operation_and_debug_error() {
    let store = CorpusErasureStore::new(faulting_storage("corpus_erasures"));
    match store.erasure_stamp("source") {
        Err(CorpusKitError::StoreUnavailable(message)) => assert_eq!(
            message, "erasure stamp read: BackendUnavailable { reason: \"injected\" }"
        ),
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn basis_load_reports_operation_and_debug_error() {
    let store = BasisStore::new(faulting_storage("corpus_provider_basis"));
    match store.load("model", "1") {
        Err(CorpusKitError::StoreUnavailable(message)) => assert_eq!(
            message, "basis load: BackendUnavailable { reason: \"injected\" }"
        ),
        other => panic!("unexpected result: {other:?}"),
    }
}
