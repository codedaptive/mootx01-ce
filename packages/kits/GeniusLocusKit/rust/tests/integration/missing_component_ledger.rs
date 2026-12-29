use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateKind, EstateLifetime, EstateProvisionParams, GeniusLocusKitError, SyncMode,
};
use genius_locus_kit::{estate_database_classifier, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_750_000_000_000;

fn storage(estate_id: Uuid, path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        estate_id, BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 }
    )).unwrap())
}

fn drawer_store(storage: &Arc<dyn Storage>) -> Arc<dyn DrawerStore> {
    Arc::new(InMemoryDrawerStore::with_dyn_storage(Arc::clone(storage), NOW, None).unwrap())
}

#[test]
fn missing_component_ledger_refuses_runtime_open_without_writes() {
    let scratch = ScratchDir::new("missing-component");
    let path = scratch.file("estate.sqlite");
    let token = estate_database_classifier::sqlite_file(&scratch.join("estate.sqlite"))
        .unwrap().expect("fresh SQLite path");
    let estate_id = Uuid::new_v4();
    let owner = || OwnerCredentials::new("missing-component");
    {
        let storage = storage(estate_id, &path);
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.provision(token, drawer_store(&storage), Arc::clone(&storage), None, owner(),
            EstateProvisionParams {
                estate_name: "Missing component".into(), kind: EstateKind::Glk,
                zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
                sync_mode: SyncMode::None, lifetime: EstateLifetime::Ephemeral,
            }, vec![EmbeddingModelConfig::Deterministic]).unwrap();
        assert_eq!(storage.current_schema_version_for("GeniusLocusKitMatrixRecords").unwrap(), 2);
        assert!(storage.table_exists("matrix_cells").unwrap());
        coordinator.close(&handle).unwrap();
        storage.close().unwrap();
    }
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(connection.execute(
            "DELETE FROM _storagekit_migrations WHERE kit_id = 'GeniusLocusKitMatrixRecords'", [],
        ).unwrap(), 1);
    }

    let reopened = storage(estate_id, &path);
    let bytes = || ["", "-wal"].map(|suffix| std::fs::read(format!("{path}{suffix}")).unwrap_or_default());
    let before = bytes();
    assert!(!before[0].is_empty());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(drawer_store(&reopened), owner(), 1, 10).unwrap();
    let refusal = coordinator.wire_substores(&handle, EstateKind::Glk, Arc::clone(&reopened),
        vec![EmbeddingModelConfig::Deterministic], NOW).unwrap_err();
    let GeniusLocusKitError::UnderlyingEstateFailure { reason } = &refusal else { panic!("{refusal:?}") };
    assert!(reason.contains(
        "GeniusLocusKitMatrixRecords schema 0 requires migration to 2; run mootx01 upgrade with the estate stopped"
    ), "{reason}");
    assert!(bytes() == before, "the refused open changed the estate files");
}
