// codechi:test rit
// Refusals: a replay naming a missing column, a source-open initialize refusal, and a
// sibling-creation failure, each returned as an error with the estate left as it was.

use persistence_kit::encryption::sqlite_open_v2;
use rusqlite::OpenFlags;
use rusqlite::ffi as sqlite_ffi;
use std::fs;

use crate::scratch;

use super::support::{geo_test_owner, make_raw_reserve_estate, read_reserve_bytes, scratch_path};

#[test]
fn stored_index_naming_a_missing_column_names_the_index() {
    let (dir, path) = scratch_path("missing-index-column");
    make_raw_reserve_estate(&path, 2, &geo_test_owner()).expect("fixture");
    {
        let conn = sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .expect("SQLite initialisation")
            .expect("open fixture");
        conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DQS_DDL, true)
            .expect("enable legacy DQS for fixture");
        conn.execute_batch("CREATE INDEX audit_hlc_idx ON fixture_rows(\"physical_time\");")
            .expect("create legacy index");
        let ddl: String = conn.query_row(
            "SELECT sql FROM sqlite_schema WHERE type = 'index' AND name = 'audit_hlc_idx'",
            [],
            |row| row.get(0),
        ).expect("stored index DDL");
        assert!(ddl.contains("\"physical_time\""), "stored DDL: {ddl}");
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").expect("checkpoint");
    }
    assert_eq!(read_reserve_bytes(&path), Some(12));
    let before = fs::read(&path).expect("read estate");
    let error = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect_err("replay must refuse the missing column");
    let display = error.to_string();
    assert!(display.contains("index \"audit_hlc_idx\""), "missing object in diagnostic: {display}");
    assert!(display.contains("no such column"), "missing SQLite cause: {display}");
    assert!(display.starts_with("geometry normalization SQLite error replaying index \"audit_hlc_idx\": "), "unexpected diagnostic: {display}");
    let debug = format!("{error:?}");
    assert!(debug.starts_with("SchemaReplay { kind: \"index\", name: \"audit_hlc_idx\", error:"), "unexpected error: {debug}");
    assert_eq!(read_reserve_bytes(&path), Some(12));
    assert_eq!(fs::read(&path).expect("read estate after refusal"), before);
    assert!(!dir.join("estate.geo_normalize_tmp.sqlite3").exists());
}

#[test]
fn source_open_initialize_refusal_is_passed_through() {
    use genius_locus_kit_migrations::GeometryNormalizationError;
    use persistence_kit::test_support::{SqliteInitializeOverride, with_sqlite_initialize_override};
    use persistence_kit::StorageError;
    use std::sync::Arc;

    let (dir, path) = scratch_path("source-init-refusal");
    make_raw_reserve_estate(&path, 2, &geo_test_owner()).expect("fixture");
    assert_eq!(read_reserve_bytes(&path), Some(12));
    let before = fs::read(&path).expect("read estate");
    let seam = Arc::new(SqliteInitializeOverride::new(|| sqlite_ffi::SQLITE_NOMEM));
    let error = with_sqlite_initialize_override(seam.clone(), || {
        genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
    }).expect_err("source open must refuse");
    assert!(matches!(error, GeometryNormalizationError::SqliteInitialize(
        StorageError::SqliteInitializeFailed { rc: sqlite_ffi::SQLITE_NOMEM }
    )), "unexpected error: {error:?}");
    assert_eq!(error.to_string(), StorageError::SqliteInitializeFailed { rc: sqlite_ffi::SQLITE_NOMEM }.to_string());
    assert_eq!(fs::read(&path).expect("read estate after refusal"), before);
    assert!(!dir.join("estate.geo_normalize_tmp.sqlite3").exists());
    assert_eq!(seam.initialiser_runs(), 1);
}

/// Verify that a sibling-creation failure (read-only parent directory) returns an error
/// rather than panicking, so the estate_registry caller can park it with `let _ = ...`.
// Unix-only: the failure this test induces -- a read-only parent directory
// blocking sibling creation -- has no portable equivalent. On Windows the
// directory stays writable, a correct implementation creates the sibling and
// returns Ok, and the assertion below fails spuriously.
#[cfg(unix)]
#[test]
fn sibling_creation_failure_returns_error() {
    // Use a dedicated subdirectory so we can mark it read-only while the test-process
    // user owns the directory — the already-created reserve=12 file stays readable
    // (open descriptors are not affected), but creating any new file in the dir fails.
    let dir = scratch::ScratchDir::new("geo-sib");
    let path = dir.join("estate.sqlite3");

    make_raw_reserve_estate(&path, 2, &geo_test_owner()).expect("make_raw_reserve_estate");

    // Make the parent directory read-only — blocks the capsule from pre-creating
    // its .geo_normalize_tmp.sqlite3 sibling file before the routed SQLite open.
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555))
            .expect("set dir read-only");
    }

    let result = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()));

    // Restore write permission so the scratch guard can remove the directory.
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o755));
    }

    // The function must return an error — not panic — when the sibling cannot be created.
    // The estate_registry caller logs and parks this error before attempting its open.
    assert!(
        result.is_err(),
        "run_geometry_normalization must return Err when sibling creation fails"
    );
}
