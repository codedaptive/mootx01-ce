// Provision timestamps must reflect the caller's seconds as epoch milliseconds.
// This is an integration test because it reopens a real SQLite estate file.

use genius_locus_kit::coordinator::EstateLifetime;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use moot_mgr::admin_payloads::EstateAdminRequest;
use moot_mgr::estate_admin::EstateAdmin;
use persistence_kit::{BackendConfiguration, EstateConfiguration, EstateEncryptionConfig};

#[test]
fn sqlite_provision_stamps_manifest_created_at_with_callers_now() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const NOW_SECS: i64 = 1_765_000_000;
    let scratch = Scratch(std::env::temp_dir().join(format!("moot-mgr-now-{}", uuid::Uuid::new_v4())));
    let estates = scratch.0.join("estates");
    let mut admin = EstateAdmin::new(estates.to_string_lossy(), scratch.0.join("identity"))
        .with_lifetime(EstateLifetime::Ephemeral);
    let request = EstateAdminRequest {
        estate_name: "TimestampScratch".into(),
        kind: "LocusOnly".into(),
        backend: "SQLite".into(),
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".into(),
        sync_mode: "None".into(),
        owner: "timestamp-tests".into(),
    };
    admin.provision(&request, NOW_SECS).expect("provision SQLite estate");
    drop(admin);

    // The storage file id differs from the estate UUID returned by provision.
    let path = std::fs::read_dir(&estates).expect("read estates directory")
        .map(|entry| entry.expect("read estate entry").path())
        .find(|path| path.extension().is_some_and(|ext| ext == "sqlite")
            && path.file_stem().and_then(|stem| stem.to_str())
                .is_some_and(|stem| uuid::Uuid::parse_str(stem).is_ok()))
        .expect("provisioned estate file");
    let file_id = uuid::Uuid::parse_str(path.file_stem().unwrap().to_str().unwrap()).unwrap();
    let mut config = EstateConfiguration::new(file_id, BackendConfiguration::Sqlite {
        path: path.to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    });
    let key = std::fs::read(persistence_kit::install_key_path(&estates)).expect("read estate key");
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    let store = SqliteDrawerStore::from_path_with_config(config, 42, None).expect("reopen estate");
    let manifest = store.read_manifest().expect("read manifest");
    assert_eq!(manifest.created_at, 1_765_000_000_000);
    assert_eq!(manifest.last_modified, 1_765_000_000_000);
}
