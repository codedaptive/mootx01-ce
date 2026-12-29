// codechi:test zit
use super::support::make_store;

#[test]
fn create_root_and_retrieve() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    assert_eq!(root.depth, 0);
    assert_eq!(root.display_name, "Estate");
    assert_eq!(root.lookup_name, "estate");
    assert!(root.is_active());
    assert!(root.parent_id.is_none());

    let fetched = store.root_node().unwrap().unwrap();
    assert_eq!(fetched.id, root.id);
}

#[test]
fn create_root_idempotent() {
    let store = make_store();
    let first = store.create_root("Estate", 1000).unwrap();
    let second = store.create_root("Estate", 1001).unwrap();
    assert_eq!(first.id, second.id);
}
