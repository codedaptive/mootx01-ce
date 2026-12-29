use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::node_store::NodeStore;
use uuid::Uuid;

impl Estate {
    /// The chest (when the write landed in one) and the room: returns the
    /// room's wing so the caller can fold the levels above, None when the
    /// container or its parent chain is missing.
    pub(super) fn rollup_room_subtree(&self, container_node_id: Uuid, now: i64) -> Result<Option<Uuid>, LocusKitError> {
        let node_store = self.node_store_ref()?;

        // ADR-027 D1: a chest carries its own root. When the write landed in
        // a chest, hash that chest first (one container, not the room), then
        // fold the room over its chests' stored roots.
        let container = match node_store.get_node(container_node_id)? {
            Some(n) => n,
            None => return Ok(None),
        };
        let room_node_id = if container.depth == NodeStore::CHEST_DEPTH {
            match container.parent_id {
                Some(chest_room) => {
                    let chest_root = self.compute_chest_merkle_root(container.id)?;
                    node_store.update_merkle_root(container.id, &chest_root, now)?;
                    chest_room
                }
                None => return Ok(None),
            }
        } else {
            container.id
        };

        // Room root — the room's direct drawers and its chests' roots.
        let room_root = self.compute_room_merkle_root(room_node_id)?;
        node_store.update_merkle_root(room_node_id, &room_root, now)?;

        let room_node = match node_store.get_node(room_node_id)? {
            Some(n) => n,
            None => return Ok(None),
        };
        Ok(room_node.parent_id)
    }

    /// Wing root — hash over the room roots in this wing.
    pub(super) fn rollup_wing_root(&self, wing_node_id: Uuid, now: i64) -> Result<(), LocusKitError> {
        let node_store = self.node_store_ref()?;
        let wing_root = self.compute_estate_or_wing_merkle_root(node_store.clone(), wing_node_id)?;
        node_store.update_merkle_root(wing_node_id, &wing_root, now)
    }

    /// Estate root — hash over the wing roots.
    pub(super) fn rollup_estate_root(&self, now: i64) -> Result<(), LocusKitError> {
        let node_store = self.node_store_ref()?;
        let root_node = match node_store.root_node()? {
            Some(n) => n,
            None => return Ok(()),
        };
        let estate_root = self.compute_estate_or_wing_merkle_root(node_store.clone(), root_node.id)?;
        node_store.update_merkle_root(root_node.id, &estate_root, now)
    }
}
