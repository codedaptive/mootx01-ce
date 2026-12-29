// topology_room_drawer_cap.rs — topology_room_drawer_cap: the order and bound of the drawers
// the `/api/graph` room level serves. Twin of Swift TopologyRoomDrawerCap.

use crate::topology_wire_drawer::TopologyWireDrawer;

/// `drawers` ordered representative first, then centrality descending, then id ascending,
/// and cut to at most `limit`; the flag says whether any were cut.
pub fn topology_room_drawer_cap(
    mut drawers: Vec<TopologyWireDrawer>,
    limit: usize,
) -> (Vec<TopologyWireDrawer>, bool) {
    drawers.sort_by(|a, b| {
        b.representative
            .cmp(&a.representative)
            .then_with(|| b.centrality.total_cmp(&a.centrality))
            .then_with(|| a.id.cmp(&b.id))
    });
    let cut = drawers.len() > limit;
    drawers.truncate(limit);
    (drawers, cut)
}
