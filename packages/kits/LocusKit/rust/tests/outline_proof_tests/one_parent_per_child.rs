// codechi:test zit
//! A child takes one parent edge only.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;

use super::support::*;

// ---------------------------------------------------------------------------
// Generic test runner — exercises both backends
// ---------------------------------------------------------------------------

fn run_one_parent_per_child(store: &dyn DrawerStore) {
    for id in &["a", "b", "c"] {
        store.add_drawer(&sample_drawer(id), NOW).unwrap();
    }
    store.add_tunnel(&parent_tunnel("c", "a", 1.0, NOW)).unwrap();

    // Second parent edge for C should fail.
    let result = store.add_tunnel(&parent_tunnel("c", "b", 2.0, NOW));
    assert!(result.is_err(), "expected error for second parent edge");
    match result.unwrap_err() {
        LocusKitError::InvalidContent(_) => {}
        other => panic!("expected InvalidContent, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// InMemory tests
// ---------------------------------------------------------------------------

#[test]
fn inmemory_one_parent_per_child() {
    run_one_parent_per_child(&open_inmemory());
}

// ---------------------------------------------------------------------------
// SQLite tests
// ---------------------------------------------------------------------------

#[test]
fn sqlite_one_parent_per_child() {
    let db = TempDb::new();
    run_one_parent_per_child(&open_sqlite(db.path.as_str()));
}
