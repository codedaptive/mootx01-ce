// codechi:test zit
use super::{make_skeleton, make_skeleton_with_names};

#[test]
fn skeleton_produces_valid_tree() {
    let skel = make_skeleton();
    assert_eq!(skel.root.depth, 0);
    assert!(skel.root.parent_id.is_none());
    assert!(skel.root.is_active());

    assert_eq!(skel.wing.depth, 1);
    assert_eq!(skel.wing.parent_id, Some(skel.root.id));
    assert_eq!(skel.wing.lookup_name, "default wing");

    assert_eq!(skel.room.depth, 2);
    assert_eq!(skel.room.parent_id, Some(skel.wing.id));
    assert_eq!(skel.room.lookup_name, "default room");
}

#[test]
fn skeleton_custom_names() {
    let skel = make_skeleton_with_names("Science", "Lab A");
    assert_eq!(skel.wing.display_name, "Science");
    assert_eq!(skel.room.display_name, "Lab A");
}

#[test]
fn skeleton_child_nodes_correct() {
    let skel = make_skeleton();
    let wings = skel.store.child_nodes(skel.root.id).unwrap();
    assert_eq!(wings.len(), 1);
    assert_eq!(wings[0].id, skel.wing.id);

    let rooms = skel.store.child_nodes(skel.wing.id).unwrap();
    assert_eq!(rooms.len(), 1);
    assert_eq!(rooms[0].id, skel.room.id);
}
