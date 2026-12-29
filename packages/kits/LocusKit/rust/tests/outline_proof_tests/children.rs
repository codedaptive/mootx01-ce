// codechi:test zit
//! Outline children: sorted by order key, and a leaf with none.

use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ---------------------------------------------------------------------------
// Generic test runner — exercises both backends
// ---------------------------------------------------------------------------

fn run_children_sorted_by_order_key(store: &dyn DrawerStore) {
    for id in &["p", "x", "y", "z"] {
        store.add_drawer(&sample_drawer(id), NOW).unwrap();
    }

    // Wire: x→p (3.0), y→p (1.0), z→p (2.0)
    store.add_tunnel(&parent_tunnel("x", "p", 3.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("y", "p", 1.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("z", "p", 2.0, NOW)).unwrap();

    let children = store.outline_children(&tid("p")).unwrap();
    assert_eq!(children.len(), 3);
    // Sorted: y(1.0), z(2.0), x(3.0)
    assert_eq!(children[0].source_drawer_id.as_deref(), Some(tid("y").as_str()));
    assert_eq!(children[1].source_drawer_id.as_deref(), Some(tid("z").as_str()));
    assert_eq!(children[2].source_drawer_id.as_deref(), Some(tid("x").as_str()));
}

fn run_leaf_has_no_children(store: &dyn DrawerStore) {
    store.add_drawer(&sample_drawer("leaf"), NOW).unwrap();
    let children = store.outline_children(&tid("leaf")).unwrap();
    assert!(children.is_empty());
}

// ---------------------------------------------------------------------------
// InMemory tests
// ---------------------------------------------------------------------------

#[test]
fn inmemory_children_sorted_by_order_key() {
    run_children_sorted_by_order_key(&open_inmemory());
}

#[test]
fn inmemory_leaf_has_no_children() {
    run_leaf_has_no_children(&open_inmemory());
}

// ---------------------------------------------------------------------------
// SQLite tests
// ---------------------------------------------------------------------------

#[test]
fn sqlite_children_sorted_by_order_key() {
    let db = TempDb::new();
    run_children_sorted_by_order_key(&open_sqlite(db.path.as_str()));
}

#[test]
fn sqlite_leaf_has_no_children() {
    let db = TempDb::new();
    run_leaf_has_no_children(&open_sqlite(db.path.as_str()));
}
