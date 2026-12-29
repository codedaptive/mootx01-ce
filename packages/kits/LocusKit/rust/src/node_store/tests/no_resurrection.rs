// codechi:test zit
use super::support::make_store;

// -----------------------------------------------------------------
// No-resurrection guard
// -----------------------------------------------------------------

#[test]
fn tombstoned_invisible_to_resolution() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("Wing", root.id, 1001).unwrap();
    store.tombstone_node(wing.id, 1002).unwrap();

    let fresh = store.create_node("Wing", root.id, 1003).unwrap();
    assert_ne!(fresh.id, wing.id);
    assert!(fresh.is_active());
    assert_eq!(fresh.lookup_name, "wing");
}

#[test]
fn fresh_allowed_with_same_lookup_as_tombstoned() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let original = store.create_node("My Wing", root.id, 1001).unwrap();
    store.tombstone_node(original.id, 1002).unwrap();

    let fresh = store.create_node("my wing", root.id, 1003).unwrap();
    assert_ne!(fresh.id, original.id);
    assert!(fresh.is_active());

    let tombstoned = store.get_node(original.id).unwrap().unwrap();
    assert!(tombstoned.is_tombstoned());
}

#[test]
fn resolution_never_flips_tombstoned_to_active() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("Wing", root.id, 1001).unwrap();
    store.tombstone_node(wing.id, 1002).unwrap();

    store.create_node("Wing", root.id, 1003).unwrap();
    store.create_node("wing", root.id, 1004).unwrap();

    let original = store.get_node(wing.id).unwrap().unwrap();
    assert!(original.is_tombstoned());
    assert_eq!(original.lifecycle, 1);
}

#[test]
fn active_and_tombstoned_coexist() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();

    let first = store.create_node("Wing", root.id, 1001).unwrap();
    store.tombstone_node(first.id, 1002).unwrap();

    let second = store.create_node("Wing", root.id, 1003).unwrap();
    store.tombstone_node(second.id, 1004).unwrap();

    let third = store.create_node("Wing", root.id, 1005).unwrap();

    assert_ne!(first.id, second.id);
    assert_ne!(second.id, third.id);

    let f = store.get_node(first.id).unwrap().unwrap();
    let s = store.get_node(second.id).unwrap().unwrap();
    let t = store.get_node(third.id).unwrap().unwrap();
    assert!(f.is_tombstoned());
    assert!(s.is_tombstoned());
    assert!(t.is_active());
}
