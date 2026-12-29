// codechi:test rit
// The hot cache on a hosted estate's backing storage: on for the cache-on config and off
// for the disabled one, on both backends.

use std::path::Path;

use genius_locus_kit::EstateKind;
use persistence_kit::cache_config::EstateCacheConfig;

use super::support::{remove_key_backup, scratch_estates_dir, TEST_NOW_SECS};
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::EstateAdmin;

#[test]
fn in_memory_live_estate_is_caching() {
    // Explicit cache-ON config (the live default), independent of the ambient
    // process environment so the test is deterministic.
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::with_cache_config(
        estates_dir.clone(),
        format!("{estates_dir}.identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("storage construction must succeed");
    drop(store);
    let uuid = admin.host_row_for_test(
        "CacheScratch",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        Some(storage),
    );
    // The CachingRowStore hot tier is wired for the InMemory estate: its backing
    // storage is constructed with the cache-on config that makes row_store() a
    // CachingRowStore.
    assert_eq!(admin.backing_storage_is_caching(&uuid), Some(true));
}

#[test]
fn sqlite_live_estate_is_caching() {
    // SQLite counterpart of `in_memory_live_estate_is_caching`.
    // SqliteDrawerStore::from_path_with_config threads the cache-on EstateConfiguration
    // into SqliteStorage, so SqliteStorage::row_store() wraps the backing SqliteRowStore
    // in a CachingRowStore LRU hot tier — identical to the InMemory path. This test
    // asserts that the SQLite estate's backing storage is caching when the host's
    // resolved cache config has enabled=true.
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::with_cache_config(
        estates_dir.clone(),
        format!("{estates_dir}.identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::Sqlite, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("storage construction must succeed");
    drop(store);
    let uuid = admin.host_row_for_test(
        "SQLiteCacheScratch",
        EstateKind::LocusOnly,
        EstateBackendKind::Sqlite,
        Some(storage),
    );
    // The CachingRowStore hot tier is wired for the SQLite estate as well:
    // its backing storage is constructed via from_path_with_config with the
    // cache-on config.
    assert_eq!(admin.backing_storage_is_caching(&uuid), Some(true));

    drop(admin);
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch SQLite estate");
    remove_key_backup(Path::new(&estates_dir));
}

#[test]
fn sqlite_cache_disabled_reverts_to_bare_store() {
    // Complement of sqlite_live_estate_is_caching: when cache is disabled the
    // SQLite estate's backing storage must NOT wrap in CachingRowStore.
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::with_cache_config(
        estates_dir.clone(),
        format!("{estates_dir}.identity"),
        EstateCacheConfig::disabled(),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::Sqlite, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("storage construction must succeed");
    drop(store);
    let uuid = admin.host_row_for_test(
        "SQLiteBareScratch",
        EstateKind::LocusOnly,
        EstateBackendKind::Sqlite,
        Some(storage),
    );
    assert_eq!(admin.backing_storage_is_caching(&uuid), Some(false));

    drop(admin);
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch SQLite estate");
    remove_key_backup(Path::new(&estates_dir));
}

#[test]
fn cache_disabled_reverts_to_bare_store() {
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::with_cache_config(
        estates_dir.clone(),
        format!("{estates_dir}.identity"),
        EstateCacheConfig::disabled(),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("storage construction must succeed");
    drop(store);
    let uuid = admin.host_row_for_test(
        "BareScratch",
        EstateKind::LocusOnly,
        EstateBackendKind::InMemory,
        Some(storage),
    );
    assert_eq!(admin.backing_storage_is_caching(&uuid), Some(false));
}
