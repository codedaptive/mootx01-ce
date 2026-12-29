// topology_level.rs — topology_level: one `/api/graph` v4 level built from a stored topology
// snapshot. Twin of Swift TopologyLevel.
//
// wings: every wing and every wing bridge. wing: the focused wing, its rooms and the room
// bridges among them. room: the focused room, its wing, its chest groups, its drawers and the
// live edges among them. An unknown focus leaves every array empty.

use std::collections::{HashMap, HashSet};

use crate::topology_bridges::topology_bridges;
use crate::topology_container_tallies::TopologyContainerTallies;
use crate::topology_edge_cap::topology_edge_cap;
use crate::topology_level_container_decode::TopologyLevelContainerDecode;
use crate::topology_level_payload::TopologyLevelPayload;
use crate::topology_level_snapshot::TopologyLevelSnapshot;
use crate::topology_room_drawer_cap::topology_room_drawer_cap;
use crate::topology_wire_chest_group::TopologyWireChestGroup;
use crate::topology_wire_drawer::TopologyWireDrawer;
use crate::topology_wire_edge::TopologyWireEdge;
use crate::topology_wire_room::TopologyWireRoom;
use crate::topology_wire_wing::TopologyWireWing;

type Placement<'a> = HashMap<&'a str, (&'a str, Option<&'a str>)>;

/// The `level` ("wings", "wing" or "room") of the snapshot bytes `data`, focused on the wing
/// or room `focus` (ignored on "wings"; "wing" and "room" read as "wings" without one).
/// No bytes, bytes that do not decode, or a pending snapshot give the pending payload. The
/// wing level serves at most `bridge_limit` room bridges, the room level at most
/// `drawer_limit` drawers and `edge_limit` edges; a cut sets `truncated`.
pub fn topology_level(
    data: Option<&[u8]>,
    level: &'static str,
    focus: Option<&str>,
    estate: Option<&str>,
    bridge_limit: usize,
    drawer_limit: usize,
    edge_limit: usize,
) -> TopologyLevelPayload {
    let focus = focus.filter(|_| level != "wings");
    let Some(snapshot) = data.and_then(TopologyLevelSnapshot::read) else {
        return TopologyLevelPayload::empty(level, focus, estate, true);
    };
    let mut payload = TopologyLevelPayload::empty(level, focus, estate, false);
    payload.generated_ts = snapshot.generated_ts.clone();
    payload.total_drawer_count = snapshot.total_drawer_count();
    let placement = snapshot.placement();
    match (level, focus) {
        ("wing", Some(focus)) => wing_level(&mut payload, &snapshot, &placement, focus, bridge_limit),
        ("room", Some(focus)) => room_level(&mut payload, &snapshot, &placement, focus, drawer_limit, edge_limit),
        _ => {
            let wing_of = |id: &str| placement.get(id).and_then(|place| place.1);
            let tallies = TopologyContainerTallies::by_container(&snapshot, wing_of);
            payload.wings = snapshot.wings.iter().map(|wing| wing_row(&snapshot, wing, &tallies)).collect();
            payload.wing_bridges = topology_bridges(&snapshot, wing_of);
        }
    }
    payload
}

fn wing_level(
    payload: &mut TopologyLevelPayload,
    snapshot: &TopologyLevelSnapshot,
    placement: &Placement,
    focus: &str,
    bridge_limit: usize,
) {
    let Some(wing) = snapshot.wings.iter().find(|wing| wing.id == focus) else { return };
    payload.wings = vec![wing_tallied(snapshot, placement, wing)];
    let room_of = |id: &str| placement.get(id).map(|place| place.0);
    let tallies = TopologyContainerTallies::by_container(snapshot, room_of);
    payload.rooms = snapshot
        .rooms
        .iter()
        .filter(|room| room.wing_id.as_deref() == Some(focus))
        .map(|room| room_row(snapshot, room, &tallies))
        .collect();
    let room_in_wing = |id: &str| placement.get(id).filter(|place| place.1 == Some(focus)).map(|place| place.0);
    let mut bridges = topology_bridges(snapshot, room_in_wing);
    payload.truncated = bridges.len() > bridge_limit;
    bridges.truncate(bridge_limit);
    payload.room_bridges = bridges;
}

fn room_level(
    payload: &mut TopologyLevelPayload,
    snapshot: &TopologyLevelSnapshot,
    placement: &Placement,
    focus: &str,
    drawer_limit: usize,
    edge_limit: usize,
) {
    let Some(room) = snapshot.rooms.iter().find(|room| room.id == focus) else { return };
    payload.wings = snapshot
        .wings
        .iter()
        .filter(|wing| room.wing_id.as_deref() == Some(wing.id.as_str()))
        .take(1)
        .map(|wing| wing_tallied(snapshot, placement, wing))
        .collect();
    let room_of = |id: &str| placement.get(id).map(|place| place.0);
    let tallies = TopologyContainerTallies::by_container(snapshot, room_of);
    payload.rooms = vec![room_row(snapshot, room, &tallies)];
    payload.chest_groups = snapshot
        .chest_groups
        .iter()
        .filter(|group| group.room_id.as_deref() == Some(focus))
        .map(|group| TopologyWireChestGroup::new(group, focus))
        .collect();
    let placed: Vec<TopologyWireDrawer> = snapshot
        .nodes
        .iter()
        .filter(|node| room_of(&node.id) == Some(focus))
        .map(|node| TopologyWireDrawer::new(node, focus))
        .collect();
    let (drawers, drawers_cut) = topology_room_drawer_cap(placed, drawer_limit);
    let ids: HashSet<&str> = drawers.iter().map(|drawer| drawer.id.as_str()).collect();
    let edges: Vec<TopologyWireEdge> = snapshot
        .live_edges()
        .filter(|edge| ids.contains(edge.source.as_str()) && ids.contains(edge.target.as_str()))
        .map(TopologyWireEdge::new)
        .collect();
    payload.truncated = drawers_cut || edges.len() > edge_limit;
    payload.edges = topology_edge_cap(edges, &drawers, edge_limit);
    payload.drawers = drawers;
}

/// The row of `wing`, tallied over every drawer placed in it.
fn wing_tallied(snapshot: &TopologyLevelSnapshot, placement: &Placement, wing: &TopologyLevelContainerDecode) -> TopologyWireWing {
    let wing_of = |id: &str| placement.get(id).and_then(|place| place.1);
    wing_row(snapshot, wing, &TopologyContainerTallies::by_container(snapshot, wing_of))
}

fn wing_row(
    snapshot: &TopologyLevelSnapshot,
    wing: &TopologyLevelContainerDecode,
    tallies: &HashMap<&str, TopologyContainerTallies>,
) -> TopologyWireWing {
    let rooms = snapshot.rooms.iter().filter(|room| room.wing_id.as_deref() == Some(wing.id.as_str())).count();
    TopologyWireWing::new(wing, rooms, tallies.get(wing.id.as_str()))
}

fn room_row(
    snapshot: &TopologyLevelSnapshot,
    room: &TopologyLevelContainerDecode,
    tallies: &HashMap<&str, TopologyContainerTallies>,
) -> TopologyWireRoom {
    let groups = snapshot.chest_groups.iter().filter(|group| group.room_id.as_deref() == Some(room.id.as_str())).count();
    TopologyWireRoom::new(room, groups, tallies.get(room.id.as_str()))
}
