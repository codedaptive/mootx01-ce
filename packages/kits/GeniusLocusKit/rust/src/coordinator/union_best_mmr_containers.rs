//! `EstateCoordinator::union_best_mmr_containers`: Each slot's container for the MMR term: its
//! `parent_node_id` (lowercase) when chest-aware diversity is in force, else `None`.

use super::*;

impl EstateCoordinator {
    /// Each slot's container for the MMR term: its `parent_node_id`
    /// (lowercase) when chest-aware diversity is in force, else `None`.
    pub(super) fn union_best_mmr_containers(
        id_refs: &[&str], drawer_index: &HashMap<String, Drawer>, chest_diversity: bool,
    ) -> Vec<Option<String>> {
        id_refs.iter().map(|id| {
            if !chest_diversity { return None; }
            drawer_index.get(*id).map(|d| d.parent_node_id.to_lowercase())
        }).collect()
    }
}
