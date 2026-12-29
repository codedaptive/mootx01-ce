// codechi:test zit
//! Unit tests: strict and skip-corrupt reads over a row with a poison timestamp.

use super::*;

// ─────────────────────────────────────────────────────────────────
// 2. query_skip_corrupt: corpus scan skips poison rows, returns rest
// ─────────────────────────────────────────────────────────────────

/// Write two clean rows and one row with a poison timestamp directly via
/// rusqlite (bypassing the clamp), then verify that `query_skip_corrupt`
/// returns the two clean rows and skips the poison one.
#[test]
fn query_skip_corrupt_skips_poison_timestamp_returns_clean_rows() {
    let (path, schema) = ts_storage_path();

    // Inject a poison timestamp directly via rusqlite, bypassing the clamp.
    // This simulates an estate that already has a corrupt row on disk.
    {
        let conn = crate::sqlite_open_v2(&*path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("raw open");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            rusqlite::params!["row-clean-1", "apple", "2024-01-15T10:00:00.000Z"],
        )
        .expect("insert clean row 1");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            // Poison: 5-digit year that parse_iso8601 cannot handle.
            rusqlite::params!["row-poison", "poison", "+58432-12-25T03:04:25.000Z"],
        )
        .expect("insert poison row");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            rusqlite::params!["row-clean-2", "banana", "2024-03-20T08:30:00.000Z"],
        )
        .expect("insert clean row 2");
    }

    // Re-open via SqliteStorage with the schema so column types are known.
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("reopen sqlite");
    storage.open(&schema).expect("apply schema");

    // Strict query must fail: the poison row is encountered and aborts.
    let strict_result = Storage::row_store(&storage).query("items", None, &[], None, None);
    assert!(
        strict_result.is_err(),
        "strict query must return Err when a corrupt timestamp row is present"
    );
    match strict_result.unwrap_err() {
        StorageError::CorruptStoredValue { column, .. } => {
            assert_eq!(column, "ts", "corrupt column must be identified as 'ts'");
        }
        other => panic!("expected CorruptStoredValue, got {:?}", other),
    }

    // Skip-corrupt query must return the two clean rows.
    let (rows, skipped) = Storage::row_store(&storage)
        .query_skip_corrupt("items", None, &[], None, None)
        .expect("query_skip_corrupt must succeed even with a poison row");

    assert_eq!(skipped, 1, "exactly one row must have been skipped");
    assert_eq!(rows.len(), 2, "the two clean rows must be returned");

    // Verify that the returned rows are the two clean ones.
    let names: Vec<&str> = rows
        .iter()
        .filter_map(|r| {
            if let Some(TypedValue::Text(s)) = r.get("name") {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect();
    assert!(names.contains(&"apple"), "clean row 1 must be present");
    assert!(names.contains(&"banana"), "clean row 2 must be present");
    assert!(!names.contains(&"poison"), "poison row must be absent");
}

// ─────────────────────────────────────────────────────────────────
// 3. query_projected_skip_corrupt: projected scan skips poison rows
// ─────────────────────────────────────────────────────────────────

/// Same scenario as above but via `query_projected_skip_corrupt`, verifying
/// the projected-scan path also skips corrupt rows rather than aborting.
#[test]
fn query_projected_skip_corrupt_skips_poison_timestamp() {
    let (path, schema) = ts_storage_path();

    {
        let conn = crate::sqlite_open_v2(&*path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("raw open");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            rusqlite::params!["r1", "cherry", "2025-06-01T00:00:00.000Z"],
        )
        .expect("insert clean row");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            rusqlite::params!["r2", "poison", "+58432-12-25T03:04:25.000Z"],
        )
        .expect("insert poison row");
    }

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("reopen sqlite");
    storage.open(&schema).expect("apply schema");

    // Project only "id" and "name" — "ts" is still in the table but not in the
    // SELECT list. query_projected_skip_corrupt issues SELECT id, name so the
    // corrupt ts column is never fetched; the row appears cleanly.
    //
    // This test verifies the projection-without-ts-column path: when the corrupt
    // column is not projected, both rows are returned because the corrupt value
    // is never read.
    let (rows, skipped) = Storage::row_store(&storage)
        .query_projected_skip_corrupt("items", &["id", "name"], None, &[], None, None)
        .expect("projected skip-corrupt must succeed");

    // When projecting away the corrupt column, both rows are readable.
    assert_eq!(skipped, 0, "no rows skipped when corrupt column is not projected");
    assert_eq!(rows.len(), 2, "both rows must be returned when ts is not in the projection");

    // Now project WITH the timestamp column — the poison row must be skipped.
    let (rows_with_ts, skipped_with_ts) = Storage::row_store(&storage)
        .query_projected_skip_corrupt("items", &["id", "name", "ts"], None, &[], None, None)
        .expect("projected skip-corrupt with ts column must succeed");

    assert_eq!(skipped_with_ts, 1, "poison row must be skipped when ts is projected");
    assert_eq!(rows_with_ts.len(), 1, "only clean row must be returned");
}

/// The strict counterpart of the test above (PERSISTENCEKIT_SPEC I-3b,
/// S-170). A corrupt `ts` cell the projection does not name is never
/// decoded, so the strict projected read returns both rows, each holding
/// only the named columns. Naming `ts` raises CorruptStoredValue on the
/// strict read, where the lenient scan above skips the row.
#[test]
fn query_projected_strict_ignores_an_unselected_corrupt_timestamp() {
    let (path, schema) = ts_storage_path();

    {
        let conn = crate::sqlite_open_v2(&*path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("raw open");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            rusqlite::params!["r1", "cherry", "2025-06-01T00:00:00.000Z"],
        )
        .expect("insert clean row");
        conn.execute(
            "INSERT INTO \"items\" (\"id\", \"name\", \"ts\") VALUES (?, ?, ?)",
            // Poison: the 5-digit year that parse_iso8601 cannot read.
            rusqlite::params!["r2", "poison", "+58432-12-25T03:04:25.000Z"],
        )
        .expect("insert poison row");
    }

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("reopen sqlite");
    storage.open(&schema).expect("apply schema");

    let rows = Storage::row_store(&storage)
        .query_projected("items", &["id", "name"], None, &[], None, None)
        .expect("strict projected read must not raise on an unselected corrupt cell");
    assert_eq!(rows.len(), 2, "both rows are returned when ts is not selected");
    for row in &rows {
        let mut keys: Vec<&str> = row.values.keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(keys, vec!["id", "name"], "a projected row carries only the named columns");
    }

    match Storage::row_store(&storage).query_projected("items", &["id", "name", "ts"], None, &[], None, None) {
        Err(StorageError::CorruptStoredValue { column, .. }) => {
            assert_eq!(column, "ts", "naming the corrupt column must raise on it");
        }
        other => panic!("selecting the corrupt ts must raise CorruptStoredValue, got {other:?}"),
    }
}
