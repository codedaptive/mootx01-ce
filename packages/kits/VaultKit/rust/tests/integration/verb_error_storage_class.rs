use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, EncodeSpeed};
use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials};
use persistence_kit::{error::StorageError, StorageErrorClass};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge, VaultKitError};

use super::resident_support::NOW;
use crate::common::{fault_storage::{fault_storage, FaultPoint}, TempPath};

#[test]
fn import_vault_preserves_storage_classes_and_classless_errors() {
    let cases = [
        ("coordinator storage", FaultPoint::FullSkipCorruptScan("drawers"), StorageError::BackendUnavailable { reason: "injected read".into() }, Some(("tombstonedLineageIDs", StorageErrorClass::BackendUnavailable))),
        ("diary conflict", FaultPoint::Insert("diary"), StorageError::TransactionConflict { detail: "injected conflict".into() }, Some(("addDiaryEntry", StorageErrorClass::TransactionConflict))),
        ("diary corruption", FaultPoint::Insert("diary"), StorageError::CorruptStoredValue { table: "diary".into(), column: "entry".into(), stored_text: "invalid".into() }, Some(("addDiaryEntry", StorageErrorClass::CorruptStoredValue))),
        ("closed estate", FaultPoint::Never, StorageError::BackendUnavailable { reason: "unused".into() }, None),
    ];
    let mut failed = Vec::new();
    for (label, point, error, expected) in cases {
        let run = std::panic::catch_unwind(|| {
            let reason = error.to_string();
            let (fault, storage) = fault_storage(point, error);
            let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
            let mut coordinator = EstateCoordinator::new();
            let handle = coordinator.open(store, OwnerCredentials::new("storage-class-test"), 0, 100).unwrap();
            if expected.is_none() { coordinator.close(&handle).unwrap(); }
            let coordinator = Arc::new(Mutex::new(coordinator));
            let vault = TempPath::dir("vault-storage-class");
            let mut bridge = VaultBridge::new(coordinator, Box::new(ObsidianAdapter::new()), DrawerMapping::default());
            fault.set_armed(true);
            let result = bridge.import_vault(vault.path(), &handle, NOW, None, EncodeSpeed::Foreground);
            match (expected, result) {
                (Some((expected_verb, expected_class)), Err(VaultKitError::StorageFailure { verb, class, reason: actual_reason })) => {
                    assert_eq!(fault.hits(), 1, "{label}");
                    assert_eq!(verb, expected_verb, "{label}");
                    assert_eq!(class, expected_class, "{label}");
                    assert_eq!(actual_reason, reason, "{label}");
                }
                (None, Err(VaultKitError::VerbError(text))) => assert_eq!(
                    text,
                    format!("estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()),
                    "{label}"
                ),
                (_, other) => panic!("{label}: unexpected result: {other:?}"),
            }
        });
        if run.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
