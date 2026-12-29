// codechi:test zit
//! B-14 wiring tests: `merge_shard` evicts the storage's own hot tier (F-8, K-397).

use super::support_backends::{cache_on, sqlite_config, sqlite_config_at};
use super::support_rows::{items_schema, row, val};
use super::support_rounds::{hot_tier, await_seed_applied};
use crate::cache_config::EstateCacheConfig;
use crate::sqlite::SqliteStorage;
use crate::storage::Storage;
use crate::test_scratch::ScratchDir;
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────
// merge_shard evicts the storage's own hot tier (F-8, K-397)
// ─────────────────────────────────────────────────────────────────

/// F-8 and K-397, SQLite. `merge_shard` runs caller SQL on the estate
/// connection and emits no `TableChange`, so the merge must evict the estate's
/// own hot tier, as a transaction end does. The estate warms row `id`. A shard
/// built with the same table holds `id` with a new value, and the merge copies
/// it with `INSERT OR REPLACE`. The read through `row_store()` must return the
/// new value at once: no sleep, no poll. InMemory and PostgreSQL have no merge
/// override (the `Storage::merge_shard` default refuses), so there is no twin.
#[test]
fn merge_shard_evicts_cached_row_sqlite() {
    let dir = ScratchDir::new("pk_r14_merge");
    let estate = SqliteStorage::new(sqlite_config(&dir, cache_on())).expect("open sqlite storage");
    estate.open(&items_schema()).expect("open items");
    let id = Uuid::new_v4();

    let probe = estate
        .cache_invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    let rows = estate.row_store();
    rows.insert("items", row(id, "estate-before")).expect("seed estate row");
    await_seed_applied(&probe, id, "merge_shard, estate seed");
    assert_eq!(
        val(&*rows, id).as_deref(),
        Some("estate-before"),
        "the warm read sees the seeded estate value"
    );
    let hot = hot_tier(&probe, "merge_shard");
    assert!(
        hot.is_cached("items", id),
        "precondition: row {id} is in the hot tier before the merge"
    );

    let shard_path = dir.file("shard.sqlite");
    let shard = SqliteStorage::new(sqlite_config_at(shard_path.clone(), EstateCacheConfig::disabled()))
        .expect("open shard storage");
    shard.open(&items_schema()).expect("open shard items");
    shard
        .row_store()
        .insert("items", row(id, "shard-after"))
        .expect("seed shard row");
    shard.close().expect("close shard");

    estate
        .merge_shard(
            &shard_path,
            &["INSERT OR REPLACE INTO main.items SELECT * FROM shard.items".to_string()],
        )
        .expect("merge the shard");

    assert_eq!(
        val(&*rows, id).as_deref(),
        Some("shard-after"),
        "merge_shard must evict the estate's warm entry for row {id}: the copy wrote \
         the shard's value to the estate table, and the hot tier still answers the old one"
    );
}

/// F-8 (K-415), failure path, SQLite (control). The twin of Swift
/// `failingMergeLeavesCacheAgreeingWithStore`. A merge whose second copy
/// statement fails returns the error and rolls back its transaction, so the row
/// keeps its estate value and the read through the cache returns that value. It
/// is the rollback control for the error return of `merge_shard`. It does not
/// pin the `TransactionCacheEviction` guard on that path: with the guard
/// removed the test stays green, because the rollback leaves the store equal to
/// the warm entry, so the guard's eviction on a failed merge is not defended
/// here. The read goes through the cache, so the store's value is not read
/// independently. It covers the rollback path only; a copy that fails after its
/// rows are durable is not reachable through the API.
#[test]
fn failing_merge_leaves_cache_agreeing_with_store_sqlite() {
    let dir = ScratchDir::new("pk_r14_merge_fails");
    let estate = SqliteStorage::new(sqlite_config(&dir, cache_on())).expect("open sqlite storage");
    estate.open(&items_schema()).expect("open items");
    let id = Uuid::new_v4();

    let probe = estate
        .cache_invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    let rows = estate.row_store();
    rows.insert("items", row(id, "estate-before")).expect("seed estate row");
    await_seed_applied(&probe, id, "failing merge_shard, estate seed");
    assert_eq!(
        val(&*rows, id).as_deref(),
        Some("estate-before"),
        "the warm read sees the seeded estate value"
    );
    let hot = hot_tier(&probe, "failing merge_shard");
    assert!(
        hot.is_cached("items", id),
        "precondition: row {id} is in the hot tier before the failing merge"
    );

    let shard_path = dir.file("shard.sqlite");
    let shard = SqliteStorage::new(sqlite_config_at(shard_path.clone(), EstateCacheConfig::disabled()))
        .expect("open shard storage");
    shard.open(&items_schema()).expect("open shard items");
    shard
        .row_store()
        .insert("items", row(id, "shard-after"))
        .expect("seed shard row");
    shard.close().expect("close shard");

    let merged = estate.merge_shard(
        &shard_path,
        &[
            "INSERT OR REPLACE INTO main.items SELECT * FROM shard.items".to_string(),
            "INSERT INTO no_such_table SELECT * FROM shard.items".to_string(),
        ],
    );
    assert!(merged.is_err(), "the second statement must fail the merge, got {merged:?}");

    assert_eq!(
        val(&*rows, id).as_deref(),
        Some("estate-before"),
        "the copy was rolled back, so row {id} keeps its estate value and the hot tier agrees"
    );
}
