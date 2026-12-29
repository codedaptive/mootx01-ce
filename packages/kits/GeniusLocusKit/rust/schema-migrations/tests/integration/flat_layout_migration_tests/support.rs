use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::{Estate, IdentityPosture};
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const OWNER: &str = "flat-layout-tests";

pub(super) fn record(dir: &Path) -> EstateRecord {
    EstateRecord::new("default", dir.join("databases/default"))
}

pub(super) fn write(dir: &Path, names: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    for name in names {
        fs::write(dir.join(name), name.as_bytes()).unwrap();
    }
}

pub(super) fn backup(dir: &Path) -> InstallKeyBackup {
    InstallKeyBackup::Directory(dir.join("backup"))
}

fn configuration(record: &EstateRecord, dir: &Path) -> EstateConfiguration {
    EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: record.database_path().to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    }).with_install_key_backup(backup(dir))
}

pub(super) fn encrypted_flat_estate(dir: &Path) {
    let mut config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: dir.join("estate.sqlite").to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    }).with_install_key_backup(backup(dir));
    config.encryption_config = persistence_kit::EstateEncryptionConfig::full_database_with_key(vec![0x41; 32]);
    let storage = SqliteStorage::new(config).unwrap();
    storage.open(&locus_kit::schema::schema()).unwrap();
    storage.close().unwrap();
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
}

pub(super) fn seed_catalog_estate(dir: &Path, record: &EstateRecord, user_content: bool) {
    fs::create_dir_all(&record.directory).unwrap();
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(&record.database_path())
        .unwrap().unwrap();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(configuration(record, dir)).unwrap());
    let store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_storage(Arc::clone(&storage), NOW, None, false).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(new_database, store, Arc::clone(&storage), None,
        OwnerCredentials::new(OWNER), EstateProvisionParams {
            estate_name: "Flat layout test".into(), kind: EstateKind::Glk,
            zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None, lifetime: EstateLifetime::Ephemeral,
        }, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    if user_content {
        coord.capture(&handle, CaptureFrame::new("a note the user wrote", CaptureChannel::Typed,
            "notes", LatticeAnchor::udc("000"), "the-user", "test-model-v1"), NOW).unwrap();
    }
    coord.close(&handle).unwrap();
    drop(coord);
    storage.close().unwrap();
}

pub(super) fn catalog_drawers(dir: &Path, record: &EstateRecord) -> Vec<locus_kit::drawer::Drawer> {
    let storage = SqliteStorage::admit(configuration(record, dir)).unwrap().unwrap();
    storage.activate_frozen().unwrap();
    let storage: Arc<dyn Storage> = Arc::new(storage);
    let store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_storage(Arc::clone(&storage), NOW, None, true).unwrap());
    let estate = Estate::open_with_policy(store, OwnerCredentials::new(OWNER), IdentityPosture::Off, true).unwrap();
    let drawers = estate.all_drawers().unwrap();
    drop(estate);
    storage.close().unwrap();
    drawers
}

fn listing(path: &Path) -> BTreeSet<OsString> {
    fs::read_dir(path).unwrap().map(|entry| entry.unwrap().file_name()).collect()
}

pub(super) struct Snapshot {
    database: Vec<u8>,
    wal: Option<Vec<u8>>,
    estate_listing: BTreeSet<OsString>,
    configuration_listing: BTreeSet<OsString>,
    flat_files: BTreeMap<String, Vec<u8>>,
}

fn optional_bytes(path: &Path) -> Option<Vec<u8>> {
    match fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("could not read {}: {error}", path.display()),
    }
}

pub(super) fn snapshot(dir: &Path, record: &EstateRecord) -> Snapshot {
    let names = ["estate.queue.sqlite", "estate.queue.sqlite-wal", "estate.queue.sqlite-shm",
        "estate.vectors.vec", "encode.drain.lease", "estate.json", "estate.pid", "no-encrypt",
        "estate.sqlite-wal", "estate.sqlite-shm", "estate.sqlite", "db.key"];
    Snapshot {
        database: fs::read(record.database_path()).unwrap(),
        wal: optional_bytes(&record.database_wal_path()),
        estate_listing: listing(&record.directory),
        configuration_listing: listing(dir),
        flat_files: names.iter().filter_map(|name| optional_bytes(&dir.join(name))
            .map(|bytes| ((*name).to_string(), bytes))).collect(),
    }
}

pub(super) fn assert_unchanged(before: &Snapshot, dir: &Path, record: &EstateRecord) {
    let after = snapshot(dir, record);
    assert_eq!(after.database, before.database);
    match (&before.wal, &after.wal) {
        (Some(before), Some(after)) => assert_eq!(after, before),
        (None, Some(after)) => assert!(after.is_empty()),
        (None, None) => (),
        (Some(_), None) => panic!("existing WAL was removed"),
    }
    assert!(before.estate_listing.is_subset(&after.estate_listing));
    let allowed = BTreeSet::from([OsString::from("estate.sqlite-wal"), OsString::from("estate.sqlite-shm")]);
    assert!(after.estate_listing.difference(&before.estate_listing).all(|name| allowed.contains(name)));
    assert_eq!(after.configuration_listing, before.configuration_listing);
    assert_eq!(after.flat_files, before.flat_files);
}
