// codechi:test zit
use super::*;
use super::super::{AssemblerChest, AssemblerRoom};

#[test]
fn node_sets_depth_and_preserves_visible_names_for_each_kind() {
    for (kind, depth) in [
        (EstateTreeNodeKind::Wing, 1),
        (EstateTreeNodeKind::Room, 2),
        (EstateTreeNodeKind::Chest, 3),
    ] {
        let result = node("child", "parent", kind, Tally { live: 8, visible: 3 }, Some("Label".into()));
        assert_eq!(result.id, "child");
        assert_eq!(result.parent_id, "parent");
        assert_eq!(result.kind, kind);
        assert_eq!(result.depth, depth);
        assert_eq!(result.live_drawer_count, 8);
        assert!(!result.is_hidden);
        assert_eq!(result.display_name.as_deref(), Some("Label"));
        assert!(result.direct_drawers.is_none());
    }
}

#[test]
fn node_hides_name_when_no_drawers_are_visible() {
    let result = node("id", "parent", EstateTreeNodeKind::Room, Tally { live: 6, visible: 0 }, Some("Secret".into()));
    assert_eq!(result.live_drawer_count, 6);
    assert!(result.is_hidden);
    assert_eq!(result.display_name, None);
    assert!(result.direct_drawers.is_none());
}

#[test]
fn empty_wings_preserve_root_and_have_no_nodes() {
    let tree = assemble("estate-42", vec![]);
    assert_eq!(tree.root_id, "estate-42");
    assert!(tree.nodes.is_empty());
}

#[test]
fn visible_chest_has_no_display_name() {
    let tree = assemble("root", vec![AssemblerWing {
        id: "wing".into(), name: "Wing".into(), rooms: vec![AssemblerRoom {
            id: "room".into(), name: "Room".into(), direct: Tally::default(),
            chests: vec![AssemblerChest { id: "chest".into(), tally: Tally { live: 5, visible: 2 } }],
        }],
    }]);
    let chest = &tree.nodes[2];
    assert_eq!(chest.kind, EstateTreeNodeKind::Chest);
    assert_eq!(chest.id, "chest");
    assert_eq!(chest.live_drawer_count, 5);
    assert!(!chest.is_hidden);
    assert_eq!(chest.display_name, None);
}

#[test]
fn direct_drawer_groups_use_direct_counts_and_visibility() {
    let tree = assemble("root", vec![AssemblerWing {
        id: "w".into(), name: "Wing".into(), rooms: vec![
            AssemblerRoom { id: "visible".into(), name: "Visible".into(), direct: Tally { live: 4, visible: 2 }, chests: vec![] },
            AssemblerRoom { id: "private".into(), name: "Private".into(), direct: Tally { live: 7, visible: 0 }, chests: vec![
                AssemblerChest { id: "c".into(), tally: Tally { live: 3, visible: 1 } },
            ] },
            AssemblerRoom { id: "none".into(), name: "None".into(), direct: Tally::default(), chests: vec![] },
        ],
    }]);
    assert_eq!(tree.nodes[1].direct_drawers.as_ref().map(|g| (g.live_drawer_count, g.is_hidden)), Some((4, false)));
    assert_eq!(tree.nodes[2].direct_drawers.as_ref().map(|g| (g.live_drawer_count, g.is_hidden)), Some((7, true)));
    assert!(!tree.nodes[2].is_hidden);
    assert_eq!(tree.nodes[2].live_drawer_count, 10);
    assert!(tree.nodes[4].direct_drawers.is_none());
}

#[test]
fn two_wings_have_independent_preorder_subtree_sums() {
    let tree = assemble("estate", vec![
        AssemblerWing { id: "w1".into(), name: "First".into(), rooms: vec![
            AssemblerRoom { id: "r1".into(), name: "One".into(), direct: Tally { live: 2, visible: 0 }, chests: vec![
                AssemblerChest { id: "c1".into(), tally: Tally { live: 3, visible: 1 } },
            ] },
            AssemblerRoom { id: "r2".into(), name: "Two".into(), direct: Tally { live: 4, visible: 0 }, chests: vec![] },
        ] },
        AssemblerWing { id: "w2".into(), name: "Second".into(), rooms: vec![
            AssemblerRoom { id: "r3".into(), name: "Three".into(), direct: Tally { live: 6, visible: 0 }, chests: vec![
                AssemblerChest { id: "c2".into(), tally: Tally { live: 5, visible: 0 } },
            ] },
        ] },
    ]);
    assert_eq!(tree.root_id, "estate");
    assert_eq!(tree.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["w1", "r1", "c1", "r2", "w2", "r3", "c2"]);
    assert_eq!(tree.nodes.iter().map(|n| n.parent_id.as_str()).collect::<Vec<_>>(), ["estate", "w1", "r1", "w1", "estate", "w2", "r3"]);
    assert_eq!(tree.nodes.iter().map(|n| n.live_drawer_count).collect::<Vec<_>>(), [9, 5, 3, 4, 11, 11, 5]);
    assert_eq!(tree.nodes.iter().map(|n| n.is_hidden).collect::<Vec<_>>(), [false, false, false, true, true, true, true]);
    assert_eq!(tree.nodes.iter().map(|n| n.display_name.as_deref()).collect::<Vec<_>>(), [Some("First"), Some("One"), None, None, None, None, None]);
}
