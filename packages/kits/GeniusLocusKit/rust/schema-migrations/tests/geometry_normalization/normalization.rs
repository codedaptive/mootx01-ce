// codechi:test rit
// Normalization outcomes: a new estate needs none, a reserve=12 estate normalizes, a
// reserve=0 estate passes through, a second call is a no-op, and every row survives.

use persistence_kit::encryption::sqlite_open_v2;
use rusqlite::OpenFlags;

use super::support::{geo_test_owner, make_raw_reserve_estate, read_reserve_bytes, scratch_path};

// MARK: - Tests
//
// Compiled unconditionally (no feature gate): geometry
// normalization is format-agnostic, not a schema-floor concern.

/// S-234 R-4: a database this build creates (the LocusKit store open, then the
/// creation entry's layout) has zero reserved bytes per page, so geometry
/// normalization is a no-op on it. That is why `create_current_layout` runs
/// no normalization. The Swift twin is
/// `GeometryNormalizationTests.newEstateNeedsNoGeometryNormalization`.
#[test]
fn a_new_estate_needs_no_geometry_normalization() {
    use genius_locus_kit_migrations::MigrationChainExt;
    let (_dir, path) = scratch_path("new-estate");
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(&path)
        .expect("classify the path")
        .expect("an absent path is a new database");
    let store = std::sync::Arc::new(
        locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(
            &path.display().to_string(),
            1_700_000_000,
            None,
            5.0,
        )
        .expect("create a new estate"),
    );
    let mut coord = genius_locus_kit::EstateCoordinator::new();
    let handle = coord
        .open(
            store as std::sync::Arc<dyn locus_kit::drawer_store::DrawerStore>,
            locus_kit::estate_types::OwnerCredentials::new("geo-new-estate"),
            0,
            100,
        )
        .expect("open the estate");
    coord
        .create_current_layout(&handle, new_database, 1_700_000_000)
        .expect("the creation entry");
    coord.close(&handle).expect("close the estate");
    drop(coord);
    assert_eq!(read_reserve_bytes(&path), Some(0), "a new estate is created with reserve 0");
    let report = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization on a new estate");
    assert!(!report.normalized, "normalization does no work on a new estate");
}

#[test]
fn injected_reserve_estate_normalizes() {
    let (_dir, path) = scratch_path("inject");

    make_raw_reserve_estate(&path, 5, &geo_test_owner()).expect("make_raw_reserve_estate");

    let reserve_before = read_reserve_bytes(&path);
    assert_eq!(reserve_before, Some(12), "fixture must have reserve=12 before capsule");

    let report = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization must succeed on a reserve=12 plaintext estate");

    assert!(
        report.normalized,
        "capsule must report normalized=true for a reserve=12 estate"
    );
    let reserve_after = read_reserve_bytes(&path);
    assert_eq!(reserve_after, Some(0), "reserve must be 0 after normalization");
}

#[test]
fn pass_through_reserve_zero_estate_no_work() {
    let (_dir, path) = scratch_path("passthru");

    // Create via rusqlite without setting reserve (defaults to 0).
    let conn = sqlite_open_v2(&path, OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("open");
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; CREATE TABLE t (id INTEGER PRIMARY KEY);",
    )
    .expect("setup");
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .expect("checkpoint");
    drop(conn);

    assert_eq!(
        read_reserve_bytes(&path),
        Some(0),
        "reserve must be 0 before capsule"
    );

    let report = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization must not fail on reserve=0 estate");

    assert!(
        !report.normalized,
        "pass-through estate must not report normalized=true"
    );
}

#[test]
fn idempotence_second_call_no_work() {
    let (_dir, path) = scratch_path("idem");

    make_raw_reserve_estate(&path, 3, &geo_test_owner()).expect("make_raw_reserve_estate");

    let r1 = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("first call");
    assert!(r1.normalized, "first call must normalize");

    let r2 = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("second call");
    assert!(
        !r2.normalized,
        "second call must be a no-op (estate already at reserve=0)"
    );
}

#[test]
fn row_count_parity_after_normalization() {
    let (_dir, path) = scratch_path("parity");
    let row_count: usize = 7;

    make_raw_reserve_estate(&path, row_count, &geo_test_owner()).expect("make_raw_reserve_estate");

    genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization");

    let conn = sqlite_open_v2(&path, OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("open normalized file");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM fixture_rows", [], |r| r.get(0))
        .expect("count");
    assert_eq!(
        usize::try_from(count).expect("row count is non-negative"),
        row_count,
        "all rows must survive normalization"
    );
}
