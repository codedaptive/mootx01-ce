// codechi:test zit
//! The table and column probes see what the storage created.

use crate::common;
use common::ScratchDir;
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

// ─────────────────────────────────────────────────────────────────
// Probe controls: a probe that cannot see a table would make every
// "nothing left behind" assertion vacuous.
// ─────────────────────────────────────────────────────────────────

/// Positive control for the SQLite probe: a table a successful open created is
/// listed. Passes on base; the refusal tests of this suite depend on it.
#[test]
fn sqlite_probe_sees_a_table_the_storage_created() {
    let dir = ScratchDir::new("tnr_sqlite_control");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    storage.open(&schema(1, vec![table("t_ok")])).expect("a valid name opens");
    assert!(sqlite_has_table(&path, "t_ok"), "the probe must see a table that exists");
    assert!(!sqlite_has_table(&path, "t_missing"), "the probe must not invent a table");
}

/// Positive control for the InMemory probe: a table a successful open created
/// is held, and an absent one is reported as absent. Passes on base.
#[test]
fn inmemory_probe_sees_a_table_the_storage_created() {
    let storage = inmemory();
    storage.open(&schema(1, vec![table("t_ok")])).expect("a valid name opens");
    assert!(inmemory_has_table(&storage, "t_ok"), "the probe must see a table that exists");
    assert!(!inmemory_has_table(&storage, "t_missing"), "the probe must not invent a table");
}

/// Positive control for the SQLite column probe: a column a successful open
/// created is listed, and one it does not hold is not. The C2 migration cases
/// depend on this probe.
#[test]
fn sqlite_column_probe_sees_a_column_the_storage_created() {
    let dir = ScratchDir::new("tnr_sqlite_col_control");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    storage.open(&base_v1()).expect("the base opens");
    assert!(sqlite_has_column(&path, "t_ok", "c_1"), "the probe must see a column that exists");
    assert!(!sqlite_has_column(&path, "t_ok", "new-name"), "the probe must not invent a column");
}
