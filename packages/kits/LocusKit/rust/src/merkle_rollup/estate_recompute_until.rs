use super::recompute_outcome::RecomputeOutcome;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    pub fn recompute_all_merkle_roots_until(
        &self,
        now: i64,
        should_continue: &dyn Fn() -> bool,
    ) -> Result<RecomputeOutcome, LocusKitError> {
        let node_store = self.node_store_ref()?;
        let mut finished = Vec::new();

        let Some(root_node) = node_store.root_node()? else {
            return Ok(RecomputeOutcome { completed: true, finished_container_ids: finished });
        };

        let wings = node_store.child_nodes(root_node.id)?;
        for wing in &wings {
            for room in node_store.child_nodes(wing.id)? {
                for chest in node_store.active_chests(room.id)? {
                    if !should_continue() {
                        return Ok(RecomputeOutcome { completed: false, finished_container_ids: finished });
                    }
                    let chest_root = self.compute_chest_merkle_root(chest.id)?;
                    node_store.update_merkle_root(chest.id, &chest_root, now)?;
                    finished.push(chest.id);
                }
                if !should_continue() {
                    return Ok(RecomputeOutcome { completed: false, finished_container_ids: finished });
                }
                let room_root = self.compute_room_merkle_root(room.id)?;
                node_store.update_merkle_root(room.id, &room_root, now)?;
                finished.push(room.id);
            }
        }

        for wing in &wings {
            let wing_root = self.compute_estate_or_wing_merkle_root(node_store.clone(), wing.id)?;
            node_store.update_merkle_root(wing.id, &wing_root, now)?;
        }
        let estate_root = self.compute_estate_or_wing_merkle_root(node_store.clone(), root_node.id)?;
        node_store.update_merkle_root(root_node.id, &estate_root, now)?;

        Ok(RecomputeOutcome { completed: true, finished_container_ids: finished })
    }
}
