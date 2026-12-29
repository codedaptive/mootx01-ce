// codechi:test zit
//! Outline ancestors: a five-level chain, and a root with none.

use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ---------------------------------------------------------------------------
// Generic test runner — exercises both backends
// ---------------------------------------------------------------------------

fn run_five_level_ancestor_chain(store: &dyn DrawerStore) {
    for id in &["a", "b", "c", "d", "e"] {
        store.add_drawer(&sample_drawer(id), NOW).unwrap();
    }

    // Wire: B→A, C→B, D→C, E→D
    store.add_tunnel(&parent_tunnel("b", "a", 1.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("c", "b", 1.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("d", "c", 1.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("e", "d", 1.0, NOW)).unwrap();

    // Walk ancestors of E — expect [A, B, C, D] root-first.
    let ancestors = store.outline_ancestors(&tid("e")).unwrap();
    assert_eq!(ancestors.len(), 4, "expected 4 ancestors for E");
    assert_eq!(ancestors[0], tid("a"), "first ancestor should be root A");
    assert_eq!(ancestors[1], tid("b"));
    assert_eq!(ancestors[2], tid("c"));
    assert_eq!(ancestors[3], tid("d"));
}

fn run_root_has_no_ancestors(store: &dyn DrawerStore) {
    store.add_drawer(&sample_drawer("root"), NOW).unwrap();
    let ancestors = store.outline_ancestors(&tid("root")).unwrap();
    assert!(ancestors.is_empty(), "root should have no ancestors");
}

// ---------------------------------------------------------------------------
// InMemory tests
// ---------------------------------------------------------------------------

#[test]
fn inmemory_five_level_ancestor_chain() {
    run_five_level_ancestor_chain(&open_inmemory());
}

#[test]
fn inmemory_root_has_no_ancestors() {
    run_root_has_no_ancestors(&open_inmemory());
}

// ---------------------------------------------------------------------------
// SQLite tests
// ---------------------------------------------------------------------------

#[test]
fn sqlite_five_level_ancestor_chain() {
    let db = TempDb::new();
    run_five_level_ancestor_chain(&open_sqlite(db.path.as_str()));
}

#[test]
fn sqlite_root_has_no_ancestors() {
    let db = TempDb::new();
    run_root_has_no_ancestors(&open_sqlite(db.path.as_str()));
}
