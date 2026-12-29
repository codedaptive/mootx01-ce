// codechi:test zit
//! B-14 wiring tests: caching disabled starts no invalidator; enabled starts one at construction.

use super::support_backends::{cache_on, sqlite_config, inmemory_config, postgres_config, fixture, Backend};
use crate::cache_config::EstateCacheConfig;
use crate::inmemory::InMemoryStorage;
use crate::postgres::PostgresStorage;
use crate::sqlite::SqliteStorage;
use crate::test_scratch::ScratchDir;
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────
// Caching disabled starts no invalidator; enabled starts one at construction
// ─────────────────────────────────────────────────────────────────

/// B-14, SQLite: with caching disabled, `new` starts no invalidator. With
/// caching enabled, `new` has already started one.
#[test]
fn r14_caching_disabled_starts_no_invalidator_sqlite() {
    let off_dir = ScratchDir::new("pk_r14_off");
    let off = SqliteStorage::new(sqlite_config(&off_dir, EstateCacheConfig::disabled()))
        .expect("open sqlite storage");
    assert!(
        off.cache_invalidator_probe().is_none(),
        "sqlite: caching disabled must start no invalidator"
    );

    let on_dir = ScratchDir::new("pk_r14_on");
    let on = SqliteStorage::new(sqlite_config(&on_dir, cache_on())).expect("open sqlite storage");
    assert!(
        on.cache_invalidator_probe().is_some(),
        "sqlite: caching enabled must have started an invalidator by the time new returns"
    );
}

/// B-14, InMemory: with caching disabled, `new` starts no invalidator. With
/// caching enabled, `new` has already started one.
#[test]
fn r14_caching_disabled_starts_no_invalidator_inmemory() {
    let off = InMemoryStorage::new(inmemory_config(EstateCacheConfig::disabled()));
    assert!(
        off.cache_invalidator_probe().is_none(),
        "inmemory: caching disabled must start no invalidator"
    );

    let on = InMemoryStorage::new(inmemory_config(cache_on()));
    assert!(
        on.cache_invalidator_probe().is_some(),
        "inmemory: caching enabled must have started an invalidator by the time new returns"
    );
}

/// Ruling C: every handle from an enabled storage is the same shared cache.
#[test]
fn r14_row_store_calls_share_one_cache() {
    for backend in [Backend::Sqlite, Backend::InMemory] {
        let fx = fixture(backend, cache_on());
        let first = fx.storage.row_store();
        let second = fx.storage.row_store();
        assert!(Arc::ptr_eq(&first, &second), "{backend:?}: one storage-lifetime cache");
    }
}

/// B-14, PostgreSQL: the same probe check as the other backends. Runs without a
/// server because `PostgresStorage::new` opens no connection.
#[test]
fn r14_caching_disabled_starts_no_invalidator_postgres() {
    let off = PostgresStorage::new(postgres_config(EstateCacheConfig::disabled()))
        .expect("construct postgres storage");
    assert!(
        off.cache_invalidator_probe().is_none(),
        "postgres: caching disabled must start no invalidator"
    );

    let on = PostgresStorage::new(postgres_config(cache_on())).expect("construct postgres storage");
    assert!(
        on.cache_invalidator_probe().is_some(),
        "postgres: caching enabled must have started an invalidator by the time new returns"
    );
}
