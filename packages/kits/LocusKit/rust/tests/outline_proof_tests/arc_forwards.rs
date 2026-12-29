// codechi:test zit
//! `Arc<dyn DrawerStore>` forwards the outline methods to the concrete backend.

use super::support::*;

// ---------------------------------------------------------------------------
// Arc<dyn DrawerStore> forwards FIVE methods to the concrete backend.
//
// The five are living_successor_in_lineage, outline_children, outline_ancestors,
// reparent_drawer and count_drawer_rows. A missing forward would reach the
// trait default, which refuses, so each is called through an Arc here and must
// run on the concrete InMemory backend.
// ---------------------------------------------------------------------------

#[test]
fn arc_dyn_outline_forwards_reach_concrete_backend() {
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use std::sync::Arc;

    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());

    // Seed two drawers and a parent tunnel.
    store.add_drawer(&sample_drawer("p5-root"), NOW).unwrap();
    store.add_drawer(&sample_drawer("p5-child"), NOW).unwrap();
    store.add_tunnel(&parent_tunnel("p5-child", "p5-root", 1.0, NOW)).unwrap();

    // outline_children must return the child, not DatabaseUnavailable.
    let children = store.outline_children(&tid("p5-root"))
        .expect("P5-secfix: outline_children via Arc must delegate to concrete backend");
    assert_eq!(children.len(), 1, "one child expected; P5 Arc forward broken if 0");

    // outline_ancestors must return the root.
    let ancestors = store.outline_ancestors(&tid("p5-child"))
        .expect("P5-secfix: outline_ancestors via Arc must delegate to concrete backend");
    assert_eq!(ancestors.len(), 1, "one ancestor expected; P5 Arc forward broken if 0");

    // reparent_drawer moves the child to the outline root (None parent).
    store.reparent_drawer(&tid("p5-child"), None, 0.0, "w", "r", "bilby", LATER)
        .expect("P5-secfix: reparent_drawer via Arc must delegate to concrete backend");
    let after = store.outline_ancestors(&tid("p5-child")).unwrap();
    assert!(after.is_empty(), "after reparent to root, ancestors must be empty");

    // count_drawer_rows must return 2, not DatabaseUnavailable.
    let count = store.count_drawer_rows()
        .expect("P5-secfix: count_drawer_rows via Arc must delegate to concrete backend");
    assert_eq!(count, 2, "two drawers were added; P5 Arc forward broken if error");

    // living_successor_in_lineage has no living successor (no revive wired), so it
    // must return Ok(None), not Err(DatabaseUnavailable).
    let lineage_id = tid("p5-root");
    let successor = store.living_successor_in_lineage(&lineage_id, &tid("nobody"))
        .expect("P5-secfix: living_successor_in_lineage via Arc must delegate to concrete backend");
    // The two seeded drawers share no explicit lineage; None is the correct result.
    assert!(successor.is_none(), "no revive chain seeded; successor must be None");
}
