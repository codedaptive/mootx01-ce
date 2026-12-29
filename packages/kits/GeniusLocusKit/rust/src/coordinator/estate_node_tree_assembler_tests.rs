// codechi:test zit
use super::*;
use crate::coordinator::EstateTreeNodeKind;

#[test]
fn preorder_and_subtree_sums() {
    let tree = assemble("root", vec![AssemblerWing {
        id: "wing".into(), name: "Wing".into(), rooms: vec![
            AssemblerRoom { id: "room-a".into(), name: "A".into(), direct: Tally { live: 2, visible: 1 }, chests: vec![
                AssemblerChest { id: "chest-a".into(), tally: Tally { live: 3, visible: 2 } },
                AssemblerChest { id: "chest-b".into(), tally: Tally { live: 4, visible: 0 } },
            ]},
            AssemblerRoom { id: "room-b".into(), name: "B".into(), direct: Tally { live: 1, visible: 1 }, chests: vec![] },
        ],
    }]);
    assert_eq!(tree.root_id, "root");
    assert_eq!(tree.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["wing", "room-a", "chest-a", "chest-b", "room-b"]);
    assert_eq!(tree.nodes.iter().map(|n| n.parent_id.as_str()).collect::<Vec<_>>(), ["root", "wing", "room-a", "room-a", "wing"]);
    assert_eq!(tree.nodes.iter().map(|n| n.depth).collect::<Vec<_>>(), [1, 2, 3, 3, 2]);
    assert_eq!(tree.nodes.iter().map(|n| n.kind).collect::<Vec<_>>(), [EstateTreeNodeKind::Wing, EstateTreeNodeKind::Room, EstateTreeNodeKind::Chest, EstateTreeNodeKind::Chest, EstateTreeNodeKind::Room]);
    assert_eq!(tree.nodes.iter().map(|n| n.live_drawer_count).collect::<Vec<_>>(), [10, 9, 3, 4, 1]);
}

#[test]
fn hidden_names_and_direct_drawer_flags_follow_visibility() {
    let tree = assemble("root", vec![AssemblerWing {
        id: "w".into(), name: "Wing".into(), rooms: vec![
            AssemblerRoom { id: "r".into(), name: "Room".into(), direct: Tally { live: 2, visible: 0 }, chests: vec![AssemblerChest { id: "c".into(), tally: Tally { live: 1, visible: 1 } }] },
            AssemblerRoom { id: "hidden".into(), name: "Private".into(), direct: Tally { live: 3, visible: 0 }, chests: vec![] },
            AssemblerRoom { id: "empty".into(), name: "Empty".into(), direct: Tally { live: 0, visible: 0 }, chests: vec![] },
        ],
    }, AssemblerWing { id: "empty-wing".into(), name: "Empty Wing".into(), rooms: vec![] }]);
    let nodes = &tree.nodes;
    assert_eq!(nodes.iter().map(|n| n.is_hidden).collect::<Vec<_>>(), [false, false, false, true, true, true]);
    assert_eq!(nodes.iter().map(|n| n.display_name.as_deref()).collect::<Vec<_>>(), [Some("Wing"), Some("Room"), None, None, None, None]);
    assert_eq!(nodes[1].direct_drawers.as_ref().map(|g| (g.live_drawer_count, g.is_hidden)), Some((2, true)));
    assert_eq!(nodes[3].direct_drawers.as_ref().map(|g| (g.live_drawer_count, g.is_hidden)), Some((3, true)));
    assert!(nodes[0].direct_drawers.is_none());
    assert!(nodes[2].direct_drawers.is_none());
    assert!(nodes[4].direct_drawers.is_none());
}

#[test]
fn empty_direct_group_is_absent() {
    let tree = assemble("root", vec![AssemblerWing { id: "w".into(), name: "W".into(), rooms: vec![AssemblerRoom {
        id: "r".into(), name: "R".into(), direct: Tally { live: 0, visible: 0 },
        chests: vec![AssemblerChest { id: "c".into(), tally: Tally { live: 1, visible: 1 } }],
    }] }]);
    let room = &tree.nodes[1];
    assert!(room.direct_drawers.is_none());
    assert_eq!(room.live_drawer_count, 1);
    assert!(!room.is_hidden);
    assert_eq!(room.display_name.as_deref(), Some("R"));
}

#[test]
fn direct_group_reports_six_hundred() {
    let tree = assemble("root", vec![AssemblerWing { id: "w".into(), name: "Wing".into(), rooms: vec![AssemblerRoom {
        id: "r".into(), name: "Room".into(), direct: Tally { live: 600, visible: 600 }, chests: vec![],
    }] }]);
    assert_eq!(tree.nodes.len(), 2);
    assert_eq!(tree.nodes[0].live_drawer_count, 600);
    assert_eq!(tree.nodes[1].live_drawer_count, 600);
    let group = tree.nodes[1].direct_drawers.as_ref().unwrap();
    assert_eq!(group.live_drawer_count, 600);
    assert!(!group.is_hidden);
}
