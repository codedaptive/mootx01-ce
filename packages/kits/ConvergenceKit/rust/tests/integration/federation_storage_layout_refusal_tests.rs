use std::sync::Arc;

use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncError, SyncManifest, SyncedTable};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

#[test]
fn enable_refuses_an_unupgraded_storage_layout() {
    let dir = std::env::temp_dir().join(format!("convergence-layout-refusal-{}", Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("estate.sqlite");
    {
        let raw = persistence_kit::sqlite_open_v2(&path, Default::default()).unwrap().unwrap();
        raw.execute_batch(
            r#"CREATE TABLE items (id TEXT PRIMARY KEY, note TEXT NOT NULL);
               CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER NOT NULL, applied_at INTEGER NOT NULL);
               INSERT INTO _storagekit_migrations VALUES ('test-kit', 1, 1700000000000);"#,
        ).unwrap();
    }
    let storage = Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_str().unwrap().to_owned(), busy_timeout_secs: 5.0 },
    )).unwrap());
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![SyncedTable::new("items", "id")]);
    match engine.enable(manifest, storage) {
        Err(SyncError::SchemaUpgradeRequired { detail }) => {
            assert!(detail.contains("storage layout requires migration"), "unexpected detail: {detail}");
            assert!(detail.contains("run mootx01 upgrade"), "unexpected detail: {detail}");
        }
        other => panic!("expected layout SchemaUpgradeRequired, got {other:?}"),
    }
    assert!(matches!(engine.push(), Err(SyncError::NotEnabled)));
    drop(engine);
    std::fs::remove_dir_all(dir).unwrap();
}
