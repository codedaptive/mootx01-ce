use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::{EncodeSpeed, EstateCoordinator};
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use mootx01_cli::test_support::schema_step_fixtures::sqlite;
use persistence_kit::storage::Storage;
use vault_kit::palace_bridge::PalaceBridge;

pub const NOW: i64 = 1_790_000_000_000;

const CHROMA: &str = include_str!("../../../Tests/Fixtures/UpgradePalaceFixtureChroma.sql");
const KG: &str = include_str!("../../../Tests/Fixtures/UpgradePalaceFixtureKG.sql");
pub const DOWNGRADE: &str = include_str!("../../../Tests/Fixtures/UpgradePalaceDowngrade.sql");

pub fn execute(path: &Path, sql: &str) {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    connection.execute_batch(sql).unwrap();
}

pub fn scalar(path: &Path, sql: &str) -> i64 {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    connection.query_row(sql, [], |row| row.get(0)).unwrap()
}

pub fn count(path: &Path, predicate: &str) -> i64 {
    scalar(path, &format!("SELECT COUNT(*) FROM kg_facts WHERE {predicate}"))
}

pub fn palace(root: &Path) -> PathBuf {
    let palace = root.join("palace-source");
    std::fs::create_dir_all(palace.join("palace")).unwrap();
    execute(&palace.join("palace/chroma.sqlite3"), CHROMA);
    execute(&palace.join("knowledge_graph.sqlite3"), KG);
    palace
}

pub fn provision(path: &Path) {
    let new_database = sqlite_file(path).unwrap().unwrap();
    let storage: Arc<dyn Storage> = Arc::new(sqlite(path));
    let store = SqliteDrawerStore::from_storage(Arc::clone(&storage), NOW, None, false).unwrap();
    let mut coordinator = EstateCoordinator::new().with_identity_folder(path.parent().unwrap().join("identity"));
    let handle = coordinator.provision(
        new_database,
        Arc::new(store),
        Arc::clone(&storage),
        None,
        OwnerCredentials::new("upgrade-reimport"),
        EstateProvisionParams {
            estate_name: "upgrade-reimport".to_string(),
            kind: EstateKind::Glk,
            zoom_window_low: 1,
            zoom_window_high: 10,
            framework_profile: "KnowledgeWork".to_string(),
            sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Durable,
        },
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    coordinator.close(&handle).unwrap();
    storage.close().unwrap();
}

pub fn import_palace(path: &Path, palace: &Path) {
    let storage: Arc<dyn Storage> = Arc::new(sqlite(path));
    let store = SqliteDrawerStore::from_storage(Arc::clone(&storage), NOW, None, false).unwrap();
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::new(store), OwnerCredentials::new("upgrade-reimport"), 0, 100).unwrap();
    coordinator.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], NOW).unwrap();
    let coordinator = Arc::new(Mutex::new(coordinator));
    PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(palace, &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    coordinator.lock().unwrap().close(&handle).unwrap();
    storage.close().unwrap();
}
