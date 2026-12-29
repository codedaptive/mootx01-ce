//! A bulk vault import queues every unindexed drawer across reindex passes.
//! 10,001 notes exceed the default 10,000-job pass by one; VaultKit cannot
//! lower that limit because it does not enable GLK's test seam.
//! The estate uses SQLite because in-memory storage clones its whole state per
//! transaction (persistence_kit `inmemory.rs:821-823`) and coverage opens two per
//! drawer (locus_kit `drawer_store_inmemory.rs:1277-1285`), so a 10k import goes
//! quadratic.

use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode},
    estate_database_classifier::sqlite_file,
    EncodeSpeed,
};
use locus_kit::{
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use crate::common::TempPath;

const NOW: i64 = 1_790_000_000_000;

#[test]
fn vault_import_reindex_passes_queue_all_drawers() {
    let estate_dir = TempPath::dir("vault-import-reindex-estate");
    let database_path = estate_dir.path().join("estate.sqlite");
    let new_database = sqlite_file(&database_path)
        .expect("classify database path")
        .expect("new database");
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: database_path.display().to_string(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("SQLite storage"),
    );
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).expect("store"),
    );
    let coord = Arc::new(Mutex::new(EstateCoordinator::new()));
    let handle = coord
        .lock()
        .unwrap()
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("vault-import-reindex-passes"),
            EstateProvisionParams {
                estate_name: "Vault Import Reindex Passes".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Ephemeral,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    assert!(10_001 > coord.lock().unwrap().reindex_max_jobs());

    let vault = TempPath::dir("vault-import-reindex-passes");
    for i in 0..10_001 {
        std::fs::write(
            vault.path().join(format!("note-{i}.md")),
            format!("Note {i} about quince marmalade and copper kettles.\n"),
        )
        .expect("write note");
    }

    let report = VaultBridge::new(
        Arc::clone(&coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("vault-import-reindex-passes", "test-v1"),
    )
    .import_vault(vault.path(), &handle, NOW, None, EncodeSpeed::Foreground)
    .expect("import vault");
    assert_eq!(report.drawers_written, 10_001);
    assert_eq!(report.enqueued_for_encode, 10_001);

    let (_, jobs, _, _) = coord
        .lock()
        .unwrap()
        .sweep_reindex_missing(&handle, None, NOW)
        .expect("sweep missing indexes")
        .expect("provisioned corpus");
    assert!(jobs.is_empty(), "all imported drawers must be indexed or queued");
}
