use super::node_tree_support::open;
use locus_kit::node_store::NodeStore;

const NOW: i64 = 1_750_000_000_000;

#[test]
fn empty_estate_signature_includes_root() {
    let (coordinator, handle) = open();
    assert_eq!(
        coordinator.topology_change_signature(&handle).unwrap(),
        "0,0,0,0,0,0,0,0,0,1,0"
    );
}

#[test]
fn node_sequence_changes_signature() {
    let (coordinator, handle) = open();
    let nodes = coordinator.estate_for(&handle).unwrap().node_store().unwrap();
    let root = nodes.root_node().unwrap().unwrap();
    let wing = nodes.create_node("wing", root.id, NOW).unwrap();
    let room = nodes.create_node("room", wing.id, NOW).unwrap();
    assert_eq!(
        coordinator.topology_change_signature(&handle).unwrap(),
        "0,0,0,0,0,0,0,0,0,3,0"
    );

    let name = NodeStore::chest_name(&"0".repeat(128), false, 0);
    nodes.create_chest(room.id, &name, NOW).unwrap();
    assert_eq!(
        coordinator.topology_change_signature(&handle).unwrap(),
        "0,0,0,0,0,0,0,0,0,4,0"
    );

    nodes.tombstone_node(room.id, NOW).unwrap().unwrap();
    assert_eq!(
        coordinator.topology_change_signature(&handle).unwrap(),
        "0,0,0,0,0,0,0,0,0,4,1"
    );
}

#[test]
fn node_write_changes_signature() {
    for (write, before, after) in [
        ("wing", "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        ("room", "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        ("chest", "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,4,0"),
        ("tombstoneRoom", "0,0,0,0,0,0,0,0,0,3,0", "0,0,0,0,0,0,0,0,0,3,1"),
        ("reviveChest", "0,0,0,0,0,0,0,0,0,4,1", "0,0,0,0,0,0,0,0,0,4,0"),
    ] {
        let (coordinator, handle) = open();
        let nodes = coordinator.estate_for(&handle).unwrap().node_store().unwrap();
        let root = nodes.root_node().unwrap().unwrap();
        let wing = nodes.create_node("setup wing", root.id, NOW).unwrap();
        let room = nodes.create_node("setup room", wing.id, NOW).unwrap();
        let name = NodeStore::chest_name(&"0".repeat(128), false, 0);
        if write == "reviveChest" {
            let chest = nodes.create_chest(room.id, &name, NOW).unwrap();
            nodes.tombstone_node(chest.id, NOW).unwrap().unwrap();
        }
        assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), before, "{write}");
        match write {
            "wing" => { nodes.create_node("new wing", root.id, NOW).unwrap(); }
            "room" => { nodes.create_node("new room", wing.id, NOW).unwrap(); }
            "chest" | "reviveChest" => { nodes.create_chest(room.id, &name, NOW).unwrap(); }
            "tombstoneRoom" => { nodes.tombstone_node(room.id, NOW).unwrap().unwrap(); }
            _ => unreachable!(),
        }
        assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), after, "{write}");
    }
}

#[test]
fn chest_revival_changes_signature() {
    let (coordinator, handle) = open();
    let nodes = coordinator.estate_for(&handle).unwrap().node_store().unwrap();
    let root = nodes.root_node().unwrap().unwrap();
    let wing = nodes.create_node("wing", root.id, NOW).unwrap();
    let room = nodes.create_node("room", wing.id, NOW).unwrap();
    let name = NodeStore::chest_name(&"0".repeat(128), false, 0);
    let chest = nodes.create_chest(room.id, &name, NOW).unwrap();
    nodes.tombstone_node(chest.id, NOW).unwrap().unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "0,0,0,0,0,0,0,0,0,4,1");
    nodes.create_chest(room.id, &name, NOW).unwrap();
    assert_eq!(coordinator.topology_change_signature(&handle).unwrap(), "0,0,0,0,0,0,0,0,0,4,0");
}
