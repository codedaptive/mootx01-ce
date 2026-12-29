use super::node_tree_support::{capture, current, open, rebin, NOW};
use genius_locus_kit::{coordinator::EstateTreeNodeKind, GeniusLocusKitError};
use locus_kit::adjectives::AdjectiveSensitivity::{Normal, Restricted};
use uuid::Uuid;

#[test]
fn tree_shape_and_order() {
    let (coordinator, handle) = open();
    let b = capture(&coordinator, &handle, "Zebra", "Beta", "beta memory", Normal);
    let a = capture(&coordinator, &handle, "Zebra", "Alpha", "alpha memory", Normal);
    let other = capture(&coordinator, &handle, "Aardvark", "Only", "other memory", Normal);
    rebin(&coordinator, &handle, "Zebra", "Alpha");
    let chest_id = current(&coordinator, &handle, &a).parent_node_id;
    let tree = coordinator.estate_node_tree(&handle).unwrap();
    assert_eq!(tree.root_id, tree.root_id.to_lowercase());
    assert!(Uuid::parse_str(&tree.root_id).is_ok());
    for node in &tree.nodes {
        assert_eq!(node.id, node.id.to_lowercase());
        assert_eq!(node.parent_id, node.parent_id.to_lowercase());
        assert!(Uuid::parse_str(&node.id).is_ok());
    }
    let zebra = tree.nodes.iter().position(|n| n.display_name.as_deref() == Some("Zebra")).unwrap();
    let aardvark = tree.nodes.iter().position(|n| n.display_name.as_deref() == Some("Aardvark")).unwrap();
    assert!(aardvark < zebra);
    let nodes = &tree.nodes[zebra..zebra + 4];
    assert_eq!(nodes.iter().map(|n| n.kind).collect::<Vec<_>>(), [EstateTreeNodeKind::Wing, EstateTreeNodeKind::Room, EstateTreeNodeKind::Chest, EstateTreeNodeKind::Room]);
    assert_eq!(nodes.iter().map(|n| n.depth).collect::<Vec<_>>(), [1, 2, 3, 2]);
    assert_eq!(nodes.iter().map(|n| n.live_drawer_count).collect::<Vec<_>>(), [2, 1, 1, 1]);
    assert_eq!(nodes[0].parent_id, tree.root_id);
    assert_eq!(nodes[1].id, a.parent_node_id);
    assert_eq!(nodes[1].parent_id, nodes[0].id);
    assert_eq!(nodes[2].id, chest_id);
    assert_eq!(nodes[2].parent_id, nodes[1].id);
    assert_eq!(nodes[3].id, b.parent_node_id);
    assert_eq!(nodes[3].parent_id, nodes[0].id);
    assert_eq!(nodes[1].display_name.as_deref(), Some("Alpha"));
    assert_eq!(nodes[3].display_name.as_deref(), Some("Beta"));
    assert!(tree.nodes.iter().any(|n| n.id == other.parent_node_id));
}

#[test]
fn hidden_room_does_not_hide_visible_wing() {
    let (coordinator, handle) = open();
    let visible = capture(&coordinator, &handle, "W", "Visible", "visible memory", Normal);
    let private = capture(&coordinator, &handle, "W", "Private", "private memory", Restricted);
    let nodes = coordinator.estate_for(&handle).unwrap().node_store().unwrap();
    let root = nodes.root_node().unwrap().unwrap();
    let empty = nodes.create_node("Empty Wing", root.id, NOW).unwrap();
    let tree = coordinator.estate_node_tree(&handle).unwrap();
    let private_node = tree.nodes.iter().find(|n| n.id == private.parent_node_id).unwrap();
    assert!(private_node.is_hidden);
    assert_eq!(private_node.display_name, None);
    let wing = tree.nodes.iter().find(|n| n.id == private_node.parent_id).unwrap();
    assert!(!wing.is_hidden);
    assert_eq!(wing.display_name.as_deref(), Some("W"));
    assert!(!tree.nodes.iter().find(|n| n.id == visible.parent_node_id).unwrap().is_hidden);
    let empty_node = tree.nodes.iter().find(|n| n.id == empty.id.to_string()).unwrap();
    assert!(empty_node.is_hidden);
    assert_eq!(empty_node.display_name, None);
}

#[test]
fn chest_never_has_a_display_name() {
    let (coordinator, handle) = open();
    let drawer = capture(&coordinator, &handle, "W", "R", "visible chest memory", Normal);
    rebin(&coordinator, &handle, "W", "R");
    let chest_id = current(&coordinator, &handle, &drawer).parent_node_id;
    let tree = coordinator.estate_node_tree(&handle).unwrap();
    let chest = tree.nodes.iter().find(|n| n.id == chest_id).unwrap();
    assert_eq!(chest.kind, EstateTreeNodeKind::Chest);
    assert!(!chest.is_hidden);
    assert_eq!(chest.display_name, None);
}

#[test]
fn rebinned_chest_and_direct_group() {
    let (coordinator, handle) = open();
    let visible = capture(&coordinator, &handle, "W", "R", "visible chest memory", Normal);
    rebin(&coordinator, &handle, "W", "R");
    let private = capture(&coordinator, &handle, "W", "R", "private direct memory", Restricted);
    assert_eq!(private.parent_node_id, visible.parent_node_id);
    let tree = coordinator.estate_node_tree(&handle).unwrap();
    let room = tree.nodes.iter().find(|n| n.id == private.parent_node_id).unwrap();
    assert_eq!(room.live_drawer_count, 2);
    assert!(!room.is_hidden);
    let direct = room.direct_drawers.as_ref().unwrap();
    assert_eq!(direct.live_drawer_count, 1);
    assert!(direct.is_hidden);
    assert!(tree.nodes.iter().any(|n| n.parent_id == room.id && n.kind == EstateTreeNodeKind::Chest));
}

#[test]
fn stale_handle_throws_estate_not_open() {
    let (mut coordinator, handle) = open();
    coordinator.close(&handle).unwrap();
    assert!(matches!(coordinator.estate_node_tree(&handle), Err(GeniusLocusKitError::EstateNotOpen { .. })));
}
