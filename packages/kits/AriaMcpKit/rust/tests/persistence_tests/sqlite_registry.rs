// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::scratch::ScratchDir;

use super::support::temp_sqlite_path;

// ---------------------------------------------------------------------------
// Estate-registry unit tests — new_sqlite
// ---------------------------------------------------------------------------

/// `new_sqlite` opens a fresh database and returns a working registry.
/// The default estate is accessible via the resolve path (absent estateID).
// slow: real registered SQLite open with migrations and recall wiring (5.347 s baseline solo).
#[test]
fn new_sqlite_opens_fresh_database() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("fresh");
    let registry = EstateRegistry::new_sqlite(&path, "test-owner")
        .expect("new_sqlite must succeed on a fresh path");

    // Resolving with no estateID should return the default estate — if
    // resolve returns Ok, the estate is alive and in the registry.
    let empty_args: BTreeMap<String, JsonValue> = BTreeMap::new();
    let result = registry.resolve(&empty_args, "estateID");
    assert!(
        result.is_ok(),
        "resolve with absent estateID must return the default estate"
    );

}

/// `new_sqlite` on an existing database reopens it without error.
/// This exercises the "create if absent, reopen otherwise" contract.
// slow: two real registered SQLite opens with migrations and recall wiring (5.638 s baseline solo).
#[test]
fn new_sqlite_reopens_existing_database() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("reopen");

    // First open creates the database.
    let _first = EstateRegistry::new_sqlite(&path, "test-owner").expect("first open must succeed");
    drop(_first);

    // Second open at the same path must succeed — no "already exists" error.
    let second = EstateRegistry::new_sqlite(&path, "test-owner");
    assert!(
        second.is_ok(),
        "second open of existing database must succeed"
    );

}

/// `new_sqlite` on a path whose parent directories do not yet exist SUCCEEDS:
/// PersistenceKit's `SqliteStorage::new` creates the parent dirs
/// (`create_dir_all`) before opening — intentional
/// fresh-install robustness (e.g. the moot-mgr store on a clean Windows box).
/// A deeply-nested fresh path is therefore provisioned, not rejected.
// slow: real registered SQLite first-run open through missing parent directories (5.281 s baseline solo).
#[test]
fn new_sqlite_on_nonexistent_parent_creates_dirs_and_succeeds() {
    if crate::reexec::run_in_child() {
        return;
    }

    // A nested path whose parent does not exist yet. The scratch directory holds
    // it, so the guard removes whatever the open creates.
    let scratch = ScratchDir::new("aria_mcp_no_such_dir");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch
        .join("sub")
        .join("estate.sqlite")
        .to_string_lossy()
        .into_owned();

    let result = EstateRegistry::new_sqlite(&path, "test-owner");
    assert!(
        result.is_ok(),
        "new_sqlite must create missing parent dirs and open the estate"
    );
}
