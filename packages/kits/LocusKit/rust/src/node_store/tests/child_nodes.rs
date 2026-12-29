// codechi:test zit
use super::support::make_store;

#[test]
fn child_nodes_returns_active_only() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let w1 = store.create_node("Alpha", root.id, 1001).unwrap();
    let w2 = store.create_node("Beta", root.id, 1002).unwrap();
    store.tombstone_node(w1.id, 1003).unwrap();

    let children = store.child_nodes(root.id).unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].id, w2.id);
}

#[test]
fn child_nodes_excludes_tombstoned() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let w1 = store.create_node("Alpha", root.id, 1001).unwrap();
    store.create_node("Beta", root.id, 1002).unwrap();
    store.tombstone_node(w1.id, 1003).unwrap();

    let children = store.child_nodes(root.id).unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].lookup_name, "beta");
}
