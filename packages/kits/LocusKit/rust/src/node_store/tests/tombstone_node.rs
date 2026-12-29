// codechi:test rit
use super::support::make_store;
use uuid::Uuid;

#[test]
fn tombstone_node_sets_lifecycle() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("Wing", root.id, 1001).unwrap();
    assert!(wing.is_active());

    let tombstoned = store.tombstone_node(wing.id, 1002).unwrap().unwrap();
    assert!(tombstoned.is_tombstoned());
    assert!(tombstoned.tombstoned_hlc.is_some());
    assert!(tombstoned.tombstoned_at.is_some());
}

#[test]
fn tombstone_idempotent() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("Wing", root.id, 1001).unwrap();
    let t1 = store.tombstone_node(wing.id, 1002).unwrap().unwrap();
    let t2 = store.tombstone_node(wing.id, 1003).unwrap().unwrap();
    // Same tombstoned_hlc — idempotent.
    assert_eq!(
        t1.tombstoned_hlc.unwrap().packed(),
        t2.tombstoned_hlc.unwrap().packed()
    );
}

#[test]
fn tombstone_nonexistent_returns_none() {
    let store = make_store();
    let result = store.tombstone_node(Uuid::new_v4(), 1000).unwrap();
    assert!(result.is_none());
}
