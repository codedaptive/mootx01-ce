//! Setup for the C2 vectors over an existing estate: the table listing, the seed and the assertion.

use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;

/// Every table name `sqlite_master` lists in the database at `path`, sorted. A
/// database file that does not exist holds none.
pub(super) fn sqlite_table_names(path: &str) -> Vec<String> {
    if !std::path::Path::new(path).exists() {
        return Vec::new();
    }
    let conn = persistence_kit::sqlite_open_v2(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("SQLite initialization must succeed")
    .expect("open read-only probe connection");
    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .expect("sqlite_master listing");
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .expect("sqlite_master listing")
        .map(|name| name.expect("table name"))
        .collect()
}

/// Creates the estate at `path` on a valid version-1 declaration holding one
/// table, `t_ok`, with only its key column `id`, then drops the storage. The
/// "on existing" cases in `c2_sqlite.rs` refuse against this real, populated file with a
/// second storage, the way a server re-opens an estate it created earlier.
/// (Swift has a separate `openExisting` entry; Rust's one entry for an existing
/// file is `open`, so the twin of each Swift `...OnExisting` case calls `open`.)
fn seed_valid_estate(path: &str) {
    let storage = sqlite_at(path);
    storage.open(&schema(1, vec![t_ok_with(vec![])])).expect("the seed estate opens");
}

/// Asserts that a second storage on the seeded file refuses `declared` by the
/// name `bad`, and that the file is left exactly as it was: the same tables,
/// `t_ok` still holding only `id` (no declared column was added), and the stored
/// version still 1.
pub(super) fn assert_refused_on_existing(path: &str, declared: &SchemaDeclaration, bad: &str) {
    seed_valid_estate(path);
    let before = sqlite_table_names(path);
    let reader = sqlite_at(path);
    assert_eq!(reader.open(declared), Err(refused(bad)), "open on an existing file must refuse {bad:?} by name");
    assert_eq!(reader.current_schema_version_for(KIT).unwrap(), 1, "a refused open leaves the stored version at 1");
    assert_eq!(sqlite_table_names(path), before, "a refused open must leave the table list as it was");
    assert!(sqlite_has_column(path, "t_ok", "id"), "t_ok must still hold its key column");
    assert!(!sqlite_has_column(path, "t_ok", "c_1"), "a refused open must add no declared column to t_ok");
}
