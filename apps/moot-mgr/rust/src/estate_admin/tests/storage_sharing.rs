// codechi:test rit
// `make_storage`: the token is minted for the storage the store opens over, and the drawer
// store and the coordinator share one `Storage` Arc on both backends.

use std::sync::Arc;

use genius_locus_kit::EstateLifetime;
use persistence_kit::cache_config::EstateCacheConfig;

use super::support::{remove_key_backup, TEST_NOW_SECS};
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::EstateAdmin;

#[test]
// Rust-only: no Swift twin (R-14; Swift's makeStorage mints the InMemory token too, through newInMemoryDatabase, but no Swift test pins which storage the token is for).
fn in_memory_token_is_minted_for_the_opened_storage() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    let admin = EstateAdmin::with_cache_config(
        estates_dir.to_string_lossy().into_owned(),
        estates_dir.join("identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    )
    .with_lifetime(EstateLifetime::Ephemeral);
    let (token_a, _store_a, storage_a) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::from_u128(1), TEST_NOW_SECS)
        .expect("first InMemory storage construction must succeed");
    let (_token_b, _store_b, storage_b) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::from_u128(2), TEST_NOW_SECS)
        .expect("second InMemory storage construction must succeed");

    assert!(token_a.is_for(&*storage_a).expect("identify first storage"));
    assert!(!token_a.is_for(&*storage_b).expect("identify second storage"));
}

#[test]
// Rust-only: no Swift twin (R-14, K-401; Swift's makeStorage returns one SQLiteStorage by construction, so there is no second handle to pin).
fn sqlite_storage_is_shared_with_drawer_store() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    let admin = EstateAdmin::with_cache_config(
        estates_dir.to_string_lossy().into_owned(),
        estates_dir.with_extension("identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::Sqlite, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("SQLite storage construction must succeed");

    assert!(
        Arc::ptr_eq(&store.storage().expect("drawer store exposes storage"), &storage),
        "SQLite drawer store and coordinator must share one Storage Arc"
    );
    assert!(storage.configuration().cache_config.enabled);

    drop(store);
    drop(storage);
    std::fs::remove_dir_all(&estates_dir).expect("remove scratch SQLite estate");
    remove_key_backup(&estates_dir);
}

#[test]
// Rust-only: no Swift twin (R-14, K-401; Swift's makeStorage returns one SQLiteStorage by construction, so there is no second handle to pin).
fn in_memory_storage_is_shared_with_drawer_store() {
    let estates_dir = std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    let admin = EstateAdmin::with_cache_config(
        estates_dir.to_string_lossy().into_owned(),
        estates_dir.with_extension("identity"),
        EstateCacheConfig::new(true, 8 * 1024 * 1024, 2),
    );
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("InMemory storage construction must succeed");

    assert!(
        Arc::ptr_eq(&store.storage().expect("drawer store exposes storage"), &storage),
        "InMemory drawer store and coordinator must share one Storage Arc"
    );
    assert!(storage.configuration().cache_config.enabled);
}
