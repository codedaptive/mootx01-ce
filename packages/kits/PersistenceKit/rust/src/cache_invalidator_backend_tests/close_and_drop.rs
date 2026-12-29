// codechi:test zit
//! B-14 wiring tests: close and drop stop the invalidator and release the cache.

use super::support_backends::{cache_on, sqlite_config, inmemory_config, fixture, Backend};
use super::support_rows::{items_schema, await_condition};
use crate::inmemory::InMemoryStorage;
use crate::sqlite::SqliteStorage;
use crate::storage::Storage;
use crate::test_scratch::ScratchDir;

fn close_stops_invalidator(backend: Backend) {
    let fx = fixture(backend, cache_on());
    fx.storage.open(&items_schema()).expect("open items");
    let probe = fx
        .storage
        .invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    assert!(!probe.has_exited(), "{backend:?}: the invalidator runs until close");
    // The storage stays alive, so only close can stop the thread here.
    fx.storage.close().expect("close");
    await_condition(
        &format!("{backend:?}: the invalidator thread exits on close"),
        || probe.has_exited(),
    );
}

// ─────────────────────────────────────────────────────────────────
// Close stops the invalidator while the storage is still alive
// ─────────────────────────────────────────────────────────────────

/// B-14, SQLite: `close()` stops the invalidator thread. The storage is still
/// alive when the thread exits.
#[test]
fn r14_close_stops_invalidator_sqlite() {
    close_stops_invalidator(Backend::Sqlite);
}

/// B-14, InMemory: `close()` stops the invalidator thread. The storage is still
/// alive when the thread exits.
#[test]
fn r14_close_stops_invalidator_inmemory() {
    close_stops_invalidator(Backend::InMemory);
}

// ─────────────────────────────────────────────────────────────────
// Drop stops the invalidator and releases the cache and the connection
// ─────────────────────────────────────────────────────────────────

/// B-14, SQLite: dropping the storage and every row-store handle stops the
/// invalidator thread, releases the `CachingRowStore`, and releases the
/// connection.
#[test]
fn r14_drop_stops_invalidator_and_releases_connection_sqlite() {
    let dir = ScratchDir::new("pk_r14_drop");
    let storage = SqliteStorage::new(sqlite_config(&dir, cache_on())).expect("open sqlite storage");
    storage.open(&items_schema()).expect("open items");
    let rows = storage.row_store();
    let probe = storage
        .cache_invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    let connection = storage.connection_probe();
    assert!(probe.cache_alive(), "precondition: the cache is alive while the storage is");
    assert!(
        connection.upgrade().is_some(),
        "precondition: the connection is live while the storage is"
    );

    drop(rows);
    drop(storage);

    await_condition(
        "the invalidator thread exits once the storage and its handles are dropped",
        || probe.has_exited(),
    );
    // The thread's own references go when it returns, so the release of the
    // cache and the connection is also a bounded poll.
    await_condition("the CachingRowStore is released", || !probe.cache_alive());
    await_condition("the SQLite connection is released", || {
        connection.upgrade().is_none()
    });
}

/// B-14, InMemory twin of the SQLite drop test. It checks the thread and the
/// cache only; InMemory has no connection.
#[test]
fn r14_drop_stops_invalidator_inmemory() {
    let storage = InMemoryStorage::new(inmemory_config(cache_on()));
    storage.open(&items_schema()).expect("open items");
    let rows = storage.row_store();
    let probe = storage
        .cache_invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    assert!(probe.cache_alive(), "precondition: the cache is alive while the storage is");

    drop(rows);
    drop(storage);

    await_condition(
        "the invalidator thread exits once the storage and its handles are dropped",
        || probe.has_exited(),
    );
    await_condition("the CachingRowStore is released", || !probe.cache_alive());
}
