// codechi:test zit
//! Reparenting: under another parent, and to the root.

use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ---------------------------------------------------------------------------
// Generic test runner — exercises both backends
// ---------------------------------------------------------------------------

fn run_reparent_moves_child(store: &dyn DrawerStore) {
    for id in &["a", "b", "c"] {
        store.add_drawer(&sample_drawer(id), NOW).unwrap();
    }

    // Initial: B→A, C→B
    store.add_tunnel(&parent_tunnel("b", "a", 1.0, NOW)).unwrap();
    store.add_tunnel(&parent_tunnel("c", "b", 1.0, NOW)).unwrap();

    let before = store.outline_ancestors(&tid("c")).unwrap();
    assert_eq!(before, vec![tid("a"), tid("b")]);

    // Reparent C under A directly.
    store.reparent_drawer(&tid("c"), Some(&tid("a")), 2.0, "w", "r", "bilby", LATER).unwrap();

    let after = store.outline_ancestors(&tid("c")).unwrap();
    assert_eq!(after, vec![tid("a")]);

    // A's children should include both B and C.
    let a_children = store.outline_children(&tid("a")).unwrap();
    let child_ids: Vec<Option<&str>> = a_children.iter().map(|t| t.source_drawer_id.as_deref()).collect();
    assert!(child_ids.contains(&Some(tid("b").as_str())));
    assert!(child_ids.contains(&Some(tid("c").as_str())));
}

fn run_reparent_to_root(store: &dyn DrawerStore) {
    for id in &["a", "b"] {
        store.add_drawer(&sample_drawer(id), NOW).unwrap();
    }
    store.add_tunnel(&parent_tunnel("b", "a", 1.0, NOW)).unwrap();
    assert_eq!(store.outline_ancestors(&tid("b")).unwrap(), vec![tid("a")]);

    store.reparent_drawer(&tid("b"), None, 0.0, "w", "r", "bilby", LATER).unwrap();
    assert!(store.outline_ancestors(&tid("b")).unwrap().is_empty());
}

// ---------------------------------------------------------------------------
// InMemory tests
// ---------------------------------------------------------------------------

#[test]
fn inmemory_reparent_moves_child() {
    run_reparent_moves_child(&open_inmemory());
}

#[test]
fn inmemory_reparent_to_root() {
    run_reparent_to_root(&open_inmemory());
}

// ---------------------------------------------------------------------------
// SQLite tests
// ---------------------------------------------------------------------------

#[test]
fn sqlite_reparent_moves_child() {
    let db = TempDb::new();
    run_reparent_moves_child(&open_sqlite(db.path.as_str()));
}

#[test]
fn sqlite_reparent_to_root() {
    let db = TempDb::new();
    run_reparent_to_root(&open_sqlite(db.path.as_str()));
}
