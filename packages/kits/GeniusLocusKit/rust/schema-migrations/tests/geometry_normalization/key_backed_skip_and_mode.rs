// codechi:test rit
use std::fs;

use super::support::{geo_test_owner, make_raw_reserve_estate, read_reserve_bytes, scratch_path};

// MARK: - Key-backed skip and canonical permissions

/// An estate with a sibling `db.key` and nonzero reserve is left byte-identical.
/// The guard fires and nothing is rewritten. No `#[cfg(unix)]` gate — the
/// INSTALL_KEY_FILE predicate is platform-agnostic.
#[test]
fn key_backed_estate_skip_guard() {
    let (_dir, path) = scratch_path("keybacked");

    make_raw_reserve_estate(&path, 3, &geo_test_owner()).expect("make_raw_reserve_estate");

    // Place a db.key sibling — marks this as a whole-file-encrypted estate.
    // The normalization guard must detect this file and return a no-op report
    // without touching the estate (normalizing would corrupt SQLCipher's per-page
    // IV structure, which lives in the reserved bytes we would otherwise zero out).
    let key_path = path.parent().unwrap().join("db.key");
    fs::write(&key_path, b"sentinel").expect("write db.key");

    let report = genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization must succeed (no-op) on key-backed estate");

    assert!(
        !report.normalized,
        "key-backed estate must not be normalized"
    );
    // Reserve must remain 12 — the guard must prevent any file modification.
    assert_eq!(
        read_reserve_bytes(&path),
        Some(12),
        "key-backed estate must remain at reserve=12 after guard fires"
    );
}

/// After normalization the canonical file is mode 0600.
/// The step-9 permission block sets 0600 on the canonical path after the atomic
/// rename — this test asserts the canonical's mode after a successful run.
#[cfg(unix)]
#[test]
fn canonical_mode_is_owner_only_after_normalization() {
    use std::os::unix::fs::MetadataExt;

    let (_dir, path) = scratch_path("canperm");
    make_raw_reserve_estate(&path, 5, &geo_test_owner()).expect("make_raw_reserve_estate");

    genius_locus_kit_migrations::run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("run_geometry_normalization");

    let mode = fs::metadata(&path)
        .expect("canonical file must exist after normalization")
        .mode();
    assert_eq!(
        mode & 0o777,
        0o600,
        "canonical file must have mode 0o600 after normalization"
    );
}
