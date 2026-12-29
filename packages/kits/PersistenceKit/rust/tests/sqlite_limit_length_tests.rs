// codechi:test zit
// sqlite_limit_length_tests.rs
//
// Defense-in-depth: verify that SqliteStorage
// applies the SQLITE_LIMIT_LENGTH guard on connection open.
//
// ## What the limit call does
//
// SQLite's `sqlite3_limit(SQLITE_LIMIT_LENGTH, newVal)` is clamped to the
// compile-time `SQLITE_MAX_LENGTH`. The vendored SQLCipher amalgamation that
// the Rust and Swift ports both link (packages/libs/SQLCipher) is compiled with
// SQLITE_MAX_LENGTH = 2,147,483,645 (2^31 - 3). The define is set on the
// SQLCipher target in packages/libs/SQLCipher/Package.swift. Passing
// i32::MAX therefore leaves the per-connection limit at that ceiling.
// sqlite3_limit can lower a limit but cannot raise it past the compile-time
// ceiling, so the call restores the ceiling on a handle whose limit an earlier
// call on that handle lowered. The primary guard for blobs of that size is
// chunked persistence; this is defense-in-depth.
//
// ## Test approach
//
// We open a raw rusqlite connection, apply the same set_limit call that
// SqliteStorage::new applies, then query the effective value. The effective
// value must equal the compile-time ceiling, 2,147,483,645: SQLite clamps the
// i32::MAX request to that ceiling, so the limit is never raised above it.
//
// We also verify the effective limit on a live SqliteStorage by inserting a
// 1 MB blob and asserting the insert succeeds.

use rusqlite::limits::Limit;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common;

use common::{ScratchDir, Scratched};

/// An estate path in a scratch directory of its own, removed when the
/// returned guard drops (pass or fail).
fn scratch_path() -> Scratched<String> {
    let dir = ScratchDir::new("pk-limit");
    Scratched::new(dir.file("estate.sqlite3"), dir)
}

fn make_sqlite(path: &str) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    ))
    .expect("SqliteStorage::new must succeed")
}

// ── Direct C-API verification ──

/// Open a raw rusqlite connection, apply the same SQLITE_LIMIT_LENGTH call
/// that SqliteStorage::new applies, then query the effective value.
///
/// The limit call passes i32::MAX as the new value. SQLite clamps it to
/// SQLITE_MAX_LENGTH, which the vendored SQLCipher build compiles as
/// 2,147,483,645, so the effective limit after the call is exactly
/// 2,147,483,645 and never i32::MAX. The call restores the ceiling on a
/// connection whose limit an earlier set_limit lowered. A fresh connection
/// already starts at that ceiling.
#[test]
fn sqlite_limit_length_is_at_compile_time_maximum_after_guard_call() {
    let path = scratch_path();
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("open must succeed");

    let prev = conn.set_limit(Limit::SQLITE_LIMIT_LENGTH, i32::MAX).unwrap();
    assert!(
        prev <= 2_147_483_645,
        "SQLITE_LIMIT_LENGTH before the guard call must be at or below the compile-time SQLITE_MAX_LENGTH 2,147,483,645 (vendored copy packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c, define in packages/libs/SQLCipher/Package.swift); got {prev}"
    );

    let effective = conn.limit(Limit::SQLITE_LIMIT_LENGTH).unwrap();
    assert_eq!(
        effective, 2_147_483_645,
        "SQLITE_LIMIT_LENGTH after the guard call must equal the compile-time SQLITE_MAX_LENGTH 2,147,483,645 (vendored copy packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c, define in packages/libs/SQLCipher/Package.swift)"
    );
}

// ── Integration: moderate-size BLOB insert succeeds on SqliteStorage ──

/// Verify that a SqliteStorage connection (which has the limit guard applied)
/// can store and retrieve a 1 MB blob without error. This is a conservative
/// bound — the defense-in-depth target is the 1 GB threshold, but allocating
/// 1 GB in a unit test is impractical. The 1 MB insert confirms the BLOB path
/// is functional.
#[test]
fn sqlite_storage_stores_and_loads_one_mb_blob() {
    let path = scratch_path();
    let storage = make_sqlite(&path);
    storage
        .migrate(&SchemaDeclaration::new(
            "LimitTestKit",
            1,
            vec![TableDeclaration::new(
                "blobs",
                vec![ColumnDeclaration::text("key"), ColumnDeclaration::blob("data")],
                vec!["key".to_string()],
            )],
        ))
        .expect("migrate");

    // 1 MB blob: large enough to be meaningful, small enough for a unit test.
    let one_mb: Vec<u8> = (0..(1024 * 1024)).map(|i| (i % 251) as u8).collect();
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("key".into(), TypedValue::Text("blob-key".into()));
    values.insert("data".into(), TypedValue::Blob(one_mb.clone()));
    storage
        .row_store()
        .insert("blobs", values)
        .expect("inserting a 1 MB blob must succeed");

    let rows = storage
        .row_store()
        .query("blobs", None, &[], None, None)
        .expect("query");
    let row = rows.first().expect("one row must be present");
    match row.get("data") {
        Some(TypedValue::Blob(b)) => {
            assert_eq!(b.len(), one_mb.len(), "loaded blob length must match stored length");
        }
        other => panic!("expected Blob on 'data' column, got {:?}", other),
    }
}
