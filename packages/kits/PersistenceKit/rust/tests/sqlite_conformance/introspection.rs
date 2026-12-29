// codechi:test zit
//! StorageIntrospection on SQLite.

use persistence_kit::StorageIntrospection;
use super::support::*;

// ─────────────────────────────────────────────────────────────────────
// StorageIntrospection tests for the SQLite backend.
// ─────────────────────────────────────────────────────────────────────

#[test]
fn sqlite_introspection_logical_size_non_negative() {
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    assert!(stats.logical_size_bytes >= 0, "logicalSizeBytes must be non-negative");
}

#[test]
fn sqlite_introspection_page_size_is_power_of_two() {
    // SQLite page sizes are always a power of two in [512, 65536].
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    let ps = stats.page_size.expect("SQLite backend must supply page_size");
    assert!(ps > 0, "page_size must be positive");
    assert_eq!(ps & (ps - 1), 0, "page_size must be a power of two");
}

#[test]
fn sqlite_introspection_page_count_positive() {
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    let pc = stats.page_count.expect("SQLite backend must supply page_count");
    assert!(pc > 0, "page_count must be positive after open");
}

#[test]
fn sqlite_introspection_size_equals_page_count_times_page_size() {
    // logical_size_bytes = page_count * page_size.
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    let ps = stats.page_size.expect("page_size") as i64;
    let pc = stats.page_count.expect("page_count") as i64;
    assert_eq!(
        stats.logical_size_bytes,
        pc * ps,
        "logical_size_bytes must equal page_count * page_size"
    );
}

#[test]
fn sqlite_introspection_freelist_page_count_non_negative() {
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    let fl = stats.freelist_page_count.expect("freelist_page_count");
    assert!(fl >= 0, "freelist_page_count must be non-negative");
}

#[test]
fn sqlite_introspection_wal_frame_count_non_negative() {
    // WAL mode is set at open; wal_frame_count must be present and >= 0.
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    let wfc = stats.wal_frame_count.expect("wal_frame_count must be present in WAL mode");
    assert!(wfc >= 0, "wal_frame_count must be non-negative");
}

#[test]
fn sqlite_introspection_postgres_fields_are_none() {
    // PostgreSQL-specific fields must be None for the SQLite backend.
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    assert_eq!(stats.cache_hit_ratio, None, "cache_hit_ratio must be None for SQLite");
    assert_eq!(stats.transaction_commit_count, None, "transaction_commit_count must be None for SQLite");
    assert_eq!(stats.transaction_rollback_count, None, "transaction_rollback_count must be None for SQLite");
    assert_eq!(stats.deadlock_count, None, "deadlock_count must be None for SQLite");
}

#[test]
fn sqlite_introspection_inmemory_fields_are_none() {
    // InMemory-specific fields must be None for the SQLite backend.
    let storage = make_sqlite_introspect();
    let stats = storage.stats(0).unwrap();
    assert_eq!(stats.row_count, None, "row_count must be None for SQLite");
    assert_eq!(stats.blob_count, None, "blob_count must be None for SQLite");
}

#[test]
fn sqlite_introspection_captured_at_matches_input() {
    let storage = make_sqlite_introspect();
    let now = 1_700_000_000_i64;
    let stats = storage.stats(now).unwrap();
    assert_eq!(stats.captured_at_secs, now);
}
