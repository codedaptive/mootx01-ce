use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::{estate_database_classifier, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

#[test]
fn first_frozen_kg_read_preserves_database_and_wal() {
    let dir = ScratchDir::new("frozen-first-kg-read");
    let path = dir.file("estate.sqlite");
    let token = estate_database_classifier::sqlite_file(&dir.join("estate.sqlite"))
        .unwrap().unwrap();
    let config = || EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    );
    {
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config()).unwrap());
        let store: Arc<dyn DrawerStore> = Arc::new(
            InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), 1_700_000_000, None).unwrap(),
        );
        let mut coordinator = EstateCoordinator::new().with_identity_folder(dir.join("identity"));
        coordinator.provision(token, store, storage, None, OwnerCredentials::new("owner"),
            EstateProvisionParams {
                estate_name: "Frozen KG".into(), kind: EstateKind::Glk,
                zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
                sync_mode: SyncMode::None, lifetime: EstateLifetime::Durable,
            }, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    }
    {
        let db = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(
            db.execute("DELETE FROM manifest WHERE key = 'provenance_bitmap_version'", []).unwrap(),
            1
        );
    }
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config()).unwrap());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), 1_700_000_000, None).unwrap(),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open_with_policy(store, OwnerCredentials::new("owner"), 1, 10, false, true).unwrap();
    coordinator.wire_glk_substores_readonly(
        &handle, storage, vec![EmbeddingModelConfig::Deterministic], 1_700_000_000,
    ).unwrap();
    let snapshot = || ["", "-wal"].map(|suffix| {
        match std::fs::read(format!("{path}{suffix}")) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("cannot read {suffix}: {error}"),
        }
    });
    let before = snapshot();
    assert!(before[0].is_some());
    assert!(coordinator.estate_for(&handle).unwrap().get_kg_fact("missing-fact").unwrap().is_none());
    assert_eq!(snapshot(), before);
}
