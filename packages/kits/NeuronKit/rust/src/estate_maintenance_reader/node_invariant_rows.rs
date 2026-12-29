// node_invariant_rows.rs
//
// Builds the maintenance scan's node-tree invariant rows from the bounded
// drawer corpus: one row per live Cluster-A drawer, carrying its id and its
// parent node id for the daemon's I-NT-3 (non-empty parent_node_id) check.

use genius_locus_kit::DrawerState;
use locus_kit::drawer::Drawer;

use crate::maintenance_cycle::NodeInvariantRow;

pub(super) fn node_invariant_rows(drawers: &[Drawer]) -> Vec<NodeInvariantRow> {
    // Live (non-tombstoned) Cluster-A drawers only, accepted included (the
    // decay scan leaves accepted drawers out; this check does not), in input
    // order; state from adjective bits 0-5.
    drawers
        .iter()
        .filter(|d| {
            d.tombstoned_at.is_none()
                && DrawerState::from_raw(d.adjective_bitmap & 0x3F).is_cluster_a()
        })
        .map(|d| NodeInvariantRow {
            drawer_id: d.id.clone(),
            parent_node_id: d.parent_node_id.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawer_in_state(id: &str, parent: &str, state: DrawerState) -> Drawer {
        let mut drawer = Drawer::new(id, "content", parent, "author", 0, "model");
        drawer.adjective_bitmap = (drawer.adjective_bitmap & !0x3F) | state.raw_value();
        drawer
    }

    #[test]
    fn rows_are_live_cluster_a_drawers_with_their_parent_ids() {
        let live = drawer_in_state("d-live", "P-live", DrawerState::Active);
        let mut tombstoned = drawer_in_state("d-tombstoned", "P-tombstoned", DrawerState::Active);
        tombstoned.tombstoned_at = Some(1_000);
        let superseded = drawer_in_state("d-superseded", "P-superseded", DrawerState::Superseded);

        let rows = node_invariant_rows(&[tombstoned, live, superseded]);

        assert_eq!(
            rows,
            vec![NodeInvariantRow { drawer_id: "d-live".into(), parent_node_id: "P-live".into() }]
        );
    }
}
