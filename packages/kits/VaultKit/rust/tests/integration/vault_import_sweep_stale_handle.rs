use std::sync::{Arc, Mutex, TryLockError};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode},
    estate_database_classifier::sqlite_file,
    handle::EstateHandle,
};
use locus_kit::{
    drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;
use vault_kit::{
    test_seams::{enqueue_missing_drawers, enqueue_missing_drawers_between, import_vault_in_window},
    DrawerMapping, ObsidianAdapter, VaultBridge, VaultKitError,
};

use crate::common::TempPath;

#[test]
fn import_holds_coordinator_from_snapshot_through_capture_window() {
    const NOW: i64 = 1_765_000_000_000;
    let vault = TempPath::dir("vault-import-lock-window");
    std::fs::write(vault.path().join("note.md"), "A note to import.\n").unwrap();
    let coordinator = Arc::new(Mutex::new(EstateCoordinator::new()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.lock().unwrap().open(
        store, OwnerCredentials::new("import-lock-window"), 0, 100,
    ).unwrap();
    let mut bridge = VaultBridge::new(
        Arc::clone(&coordinator), Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("import-lock-window", "test-v1"),
    );
    let second = Arc::clone(&coordinator);
    let mut blocked = Vec::new();
    let result = import_vault_in_window(&mut bridge, vault.path(), &handle, NOW, &mut || {
        blocked.push(matches!(second.try_lock(), Err(TryLockError::WouldBlock)));
    }, &mut || {});
    assert_eq!(blocked.len(), 1, "the import must invoke the window hook once");
    assert_eq!(result.unwrap().drawers_written, 1);
    assert!(blocked[0], "the coordinator must remain locked in the import window");
}

#[test]
fn import_fails_with_estate_not_open_when_closed_between_passes() {
    const NOW: i64 = 1_790_000_000_000;
    let vault = TempPath::dir("vault-import-close-between");
    std::fs::write(vault.path().join("note.md"), "A note to import.\n").unwrap();
    let estate_dir = TempPath::dir("vault-import-close-estate");
    let database_path = estate_dir.path().join("estate.sqlite");
    let new_database = sqlite_file(&database_path).unwrap().unwrap();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: database_path.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    )).unwrap());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let coordinator = Arc::new(Mutex::new(EstateCoordinator::new()));
    let handle = coordinator.lock().unwrap().provision(
        new_database, Arc::clone(&store), storage, None, OwnerCredentials::new("import-close"),
        EstateProvisionParams {
            estate_name: "Import Close".into(),
            kind: EstateKind::Glk,
            zoom_window_low: 0,
            zoom_window_high: 999,
            framework_profile: "Test".into(),
            sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Ephemeral,
        },
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    let mut bridge = VaultBridge::new(
        Arc::clone(&coordinator), Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("import-close", "test-v1"),
    );
    let drawers_before = store.all_drawers().unwrap().len();
    let mut calls = 0;
    let result = import_vault_in_window(
        &mut bridge, vault.path(), &handle, NOW, &mut || {}, &mut || {
            calls += 1;
            if calls == 1 {
                let coordinator = Arc::clone(&coordinator);
                std::thread::spawn(move || coordinator.lock().unwrap().close(&handle).unwrap())
                    .join().unwrap();
            }
        },
    );
    match result {
        Err(VaultKitError::VerbError(text)) => assert_eq!(
            text,
            format!("enqueue_missing_drawers failed: estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()),
        ),
        other => panic!("expected EstateNotOpen VerbError, got {other:?}"),
    }
    assert_eq!(calls, 1);
    let drawers = store.all_drawers().unwrap();
    assert_eq!(drawers.len(), drawers_before + 1);
    assert_eq!(drawers.iter().filter(|drawer| drawer.content.contains("A note to import.")).count(), 1);
    assert!(store.all_diary_entries().unwrap().iter()
        .all(|entry| entry.agent_name != VaultBridge::RECEIPT_AGENT_NAME));
}

#[test]
fn enqueue_refuses_unregistered_handles_and_accepts_open_estate_without_corpus() {
    for (label, state) in [("closed", 0), ("never opened", 1), ("open, no Corpus", 2)] {
        let coordinator = Mutex::new(EstateCoordinator::new());
        let handle = if state == 1 {
            EstateHandle::new([42; 16], 0, 100).unwrap()
        } else {
            let store = Arc::new(InMemoryDrawerStore::new(0, None).unwrap());
            let handle = coordinator.lock().unwrap().open(
                store as Arc<dyn DrawerStore>, OwnerCredentials::new("sweep-test"), 0, 100,
            ).unwrap();
            if state == 0 {
                coordinator.lock().unwrap().close(&handle).unwrap();
            }
            handle
        };

        let result = enqueue_missing_drawers(&coordinator, &handle, None, 0);
        if state == 2 {
            assert!(matches!(result, Ok(0)), "{label}: expected Ok(0), got {result:?}");
        } else {
            match result {
                Err(VaultKitError::VerbError(text)) => assert_eq!(
                    text,
                    format!("enqueue_missing_drawers failed: estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()),
                    "{label}"
                ),
                other => panic!("{label}: expected VerbError, got {other:?}"),
            }
        }
    }
}

#[test]
fn enqueue_missing_drawers_between_unlocks_and_refuses_after_close() {
    const NOW: i64 = 1_790_000_000_000;
    for (label, close_after_plan) in [("one pass", false), ("close after plan", true)] {
        let estate_dir = TempPath::dir("vault-sweep-between");
        let database_path = estate_dir.path().join("estate.sqlite");
        let new_database = sqlite_file(&database_path).unwrap().unwrap();
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: database_path.display().to_string(),
                busy_timeout_secs: 5.0,
            },
        )).unwrap());
        let store: Arc<dyn DrawerStore> = Arc::new(
            InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap(),
        );
        let coordinator = Mutex::new(EstateCoordinator::new());
        let handle = coordinator.lock().unwrap().provision(
            new_database, store, storage, None, OwnerCredentials::new("sweep-between"),
            EstateProvisionParams {
                estate_name: "Sweep Between".into(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".into(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Ephemeral,
            },
            vec![EmbeddingModelConfig::Deterministic],
        ).unwrap();
        coordinator.lock().unwrap().capture_batch(&handle, ["first drawer", "second drawer"]
            .into_iter().map(|content| CaptureFrame::new(
                content, CaptureChannel::Typed, "sweep-between", LatticeAnchor::udc("000"),
                "sweep-between", "test-model-v1",
            )).collect(), NOW).unwrap();

        let mut calls = 0;
        let result = enqueue_missing_drawers_between(&coordinator, &handle, None, NOW, &mut || {
            let mut guard = coordinator.try_lock().expect("coordinator must be unlocked between steps");
            calls += 1;
            if close_after_plan && calls == 1 {
                guard.close(&handle).unwrap();
            }
        });
        if close_after_plan {
            assert_eq!(calls, 1, "{label}");
            match result {
                Err(VaultKitError::VerbError(text)) => assert_eq!(
                    text,
                    format!("enqueue_missing_drawers failed: estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()),
                    "{label}"
                ),
                other => panic!("{label}: expected EstateNotOpen VerbError, got {other:?}"),
            }
        } else {
            assert_eq!(calls, 2, "{label}");
            assert!(matches!(result, Ok(2)), "{label}: expected Ok(2), got {result:?}");
        }
    }
}
