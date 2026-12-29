// codechi:test rit
//! The G5 wing filter on synthetic containment tunnels (CO-NT-2, 6 to 8).
use super::*;
use super::support::*;

/// Create (or find) the root → `wing` → `room` nodes in the estate's node
/// tree and return the ids of the root, wing and room nodes. The
/// containment-edge tests build provider edges from these real ids so the
/// G5 wing filter finds them in the estate's tree. Nodes are written straight through the
/// NodeStore rather than by a capture, which keeps the tests fast.
fn tree_node_ids(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    wing: &str,
    room: &str,
) -> (String, String, String) {
    let ns = coord.node_stores.get(h).expect("node store");
    let root = ns.create_root("estate", NOW).expect("root node");
    let wing_node = ns.create_node(wing, root.id, NOW).expect("wing node");
    let room_node = ns.create_node(room, wing_node.id, NOW).expect("room node");
    (root.id.to_string(), wing_node.id.to_string(), room_node.id.to_string())
}

// CO-NT-2: G5 wing filter on ids that are not nodes of the estate. A
// registered provider whose node ids ("root", "A", ...) are not nodes of
// the estate yields no containment tunnel for any wing: an edge is kept
// only when its child is a room or chest of the queried wing. Twin of the Swift
// `nodeTreeNative_g5_customProviderWithFakeIds_producesZeroSyntheticTunnels`
// (GLKNodeTopologyProviderTests+ContainmentEdges.swift), which asserts 0 for the same tree.
#[test]
fn co_nt2_unresolvable_provider_ids_yield_no_containment() {
    let (mut coord, h) = open_one();
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            // MemoryTopologyProvider takes (child, parent) pairs.
            [
                ("A".to_string(), "root".to_string()),
                ("B".to_string(), "root".to_string()),
                ("C".to_string(), "A".to_string()),
                ("D".to_string(), "B".to_string()),
            ]
        ));
    coord.register_node_topology(&h, provider);

    // No stored tunnels — result is purely the containment set.
    let tunnels = coord.recall_tunnels(&h, "test-wing").expect("recall_tunnels");
    let containment = tunnels.iter().filter(|t| t.label == "containment").count();
    assert_eq!(
        containment, 0,
        "G5: node ids the estate cannot resolve yield 0 containment tunnels, got {containment}"
    );
}

// CO-NT-7: G5 wing scoping through the real recall_tunnels entry. Two wings,
// each with one room, and a depth-3 chest under wing-alpha's room; the
// provider supplies the whole forest. Each wing keeps exactly the edges
// whose child is one of its rooms or chests by tree position: wing-alpha
// keeps wing→room and room→chest, wing-beta keeps its wing→room. The
// foreign wing's room and chest are dropped, and both root→wing edges are
// dropped because a wing node is never a room or chest of any wing.
// Swift keeps the same sets (GeniusLocusKit+recallTunnels.swift through
// wingContainerNodeIds).
#[test]
fn co_nt7_g5_wing_filter_keeps_only_own_wing_children() {
    let (mut coord, h) = open_one();
    let (root, wing_a, room_a) = tree_node_ids(&coord, &h, "wing-alpha", "alpha-room");
    let (_, wing_b, room_b) = tree_node_ids(&coord, &h, "wing-beta", "beta-room");
    let chest_a = coord
        .node_stores
        .get(&h)
        .expect("node store")
        .create_node("alpha-chest", Uuid::parse_str(&room_a).expect("room id"), NOW)
        .expect("chest node")
        .id
        .to_string();
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            // (child, parent) pairs: the full estate forest.
            [
                (wing_a.clone(), root.clone()),
                (wing_b.clone(), root.clone()),
                (room_a.clone(), wing_a.clone()),
                (room_b.clone(), wing_b.clone()),
                (chest_a.clone(), room_a.clone()),
            ]
        ));
    coord.register_node_topology(&h, provider);

    let edges_for = |wing: &str| -> std::collections::BTreeSet<(String, String)> {
        coord
            .recall_tunnels(&h, wing)
            .expect("recall_tunnels")
            .into_iter()
            .filter(|t| t.label == "containment")
            .map(|t| (t.source_drawer_id.unwrap(), t.target_drawer_id.unwrap()))
            .collect()
    };
    assert_eq!(
        edges_for("wing-alpha"),
        [(wing_a.clone(), room_a.clone()), (room_a.clone(), chest_a.clone())]
            .into_iter()
            .collect(),
        "wing-alpha keeps only its own wing→room and room→chest edges"
    );
    assert_eq!(
        edges_for("wing-beta"),
        [(wing_b.clone(), room_b.clone())].into_iter().collect(),
        "wing-beta keeps only its own wing→room edge"
    );
}

// CO-NT-8: G5 excludes root→wing edges by tree position, not by name. The
// queried wing's display name equals the estate root's, and a second wing
// sits beside it. The recall of that wing keeps only its own wing→room
// edge: neither root→wing edge, so the other wing's node id never appears.
// Twin of the Swift
// `nodeTreeNative_g5_wingNamedLikeRoot_keepsOnlyOwnContainment`.
#[test]
fn co_nt8_g5_wing_named_like_root_keeps_only_own_containment() {
    let (mut coord, h) = open_one();
    // create_root returns the estate's existing root when it has one, so
    // the root's display name is read back rather than assumed.
    let root_name = coord
        .node_stores
        .get(&h)
        .expect("node store")
        .create_root("estate", NOW)
        .expect("root node")
        .display_name;
    let (root, wing_e, room_e) = tree_node_ids(&coord, &h, &root_name, "own-room");
    let (_, wing_o, room_o) = tree_node_ids(&coord, &h, "other-wing", "other-room");
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            // (child, parent) pairs: the full estate forest.
            [
                (wing_e.clone(), root.clone()),
                (wing_o.clone(), root.clone()),
                (room_e.clone(), wing_e.clone()),
                (room_o.clone(), wing_o.clone()),
            ]
        ));
    coord.register_node_topology(&h, provider);

    let edges: std::collections::BTreeSet<(String, String)> = coord
        .recall_tunnels(&h, &root_name)
        .expect("recall_tunnels")
        .into_iter()
        .filter(|t| t.label == "containment")
        .map(|t| (t.source_drawer_id.unwrap(), t.target_drawer_id.unwrap()))
        .collect();
    assert_eq!(
        edges,
        [(wing_e.clone(), room_e.clone())].into_iter().collect(),
        "a wing named like the root keeps only its own wing→room edge"
    );
}

// CO-NT-6: synthetic containment tunnels carry the exact field values
// specified in the INTERFACE doc (id format, label, filed_at = i64::MIN,
// added_by = "nodeTopologyProvider", source/target_drawer_id = parent/child).
#[test]
fn co_nt6_synthetic_tunnel_field_values() {
    let (mut coord, h) = open_one();
    // Real node ids: the G5 wing filter keeps an edge only when its child
    // is a room or chest of the queried wing, so the kept child is a room of wing "w".
    // The second edge's ids are not nodes of the estate, so G5 drops it and
    // exactly one tunnel remains.
    let (_, wing_id, room_id) = tree_node_ids(&coord, &h, "w", "r");
    let provider: Arc<dyn crate::node_topology::NodeTopologyProvider> =
        Arc::new(crate::node_topology::MemoryTopologyProvider::new(
            // (child, parent): wing node → room node, and an unresolvable P → X.
            [
                (room_id.clone(), wing_id.clone()),
                ("X".to_string(), "P".to_string()),
            ]
        ));
    coord.register_node_topology(&h, provider);

    let tunnels = coord.recall_tunnels(&h, "w").expect("recall_tunnels");
    assert_eq!(tunnels.len(), 1, "expected exactly 1 synthetic tunnel");
    let t = &tunnels[0];

    // id format: "containment:<parent>:<child>"
    assert_eq!(t.id, format!("containment:{wing_id}:{room_id}"),
        "id must be 'containment:<parent>:<child>'");
    // label discriminator
    assert_eq!(t.label, "containment", "label must be 'containment'");
    // source_drawer_id = parent node id (the wing node)
    assert_eq!(t.source_drawer_id.as_deref(), Some(wing_id.as_str()),
        "source_drawer_id must be the parent node id");
    // target_drawer_id = child node id (the room node)
    assert_eq!(t.target_drawer_id.as_deref(), Some(room_id.as_str()),
        "target_drawer_id must be the child node id");
    // filed_at = i64::MIN (the distant-past sentinel)
    assert_eq!(t.filed_at, i64::MIN,
        "filed_at must be i64::MIN (Rust parity of Swift Date.distantPast)");
    // provenance marker
    assert_eq!(t.added_by, "nodeTopologyProvider",
        "added_by must be 'nodeTopologyProvider'");
    // All bitmaps zero (default active/normal state)
    assert_eq!(t.adjective_bitmap, 0, "adjective_bitmap must be 0");
    assert_eq!(t.operational_bitmap, 0, "operational_bitmap must be 0");
    assert_eq!(t.provenance_bitmap, 0, "provenance_bitmap must be 0");
}
