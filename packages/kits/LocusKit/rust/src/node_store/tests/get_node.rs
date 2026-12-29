// codechi:test zit
use super::support::make_store;
use uuid::Uuid;

#[test]
fn get_node_by_id() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let fetched = store.get_node(root.id).unwrap().unwrap();
    assert_eq!(fetched.id, root.id);

    let missing = store.get_node(Uuid::new_v4()).unwrap();
    assert!(missing.is_none());
}
