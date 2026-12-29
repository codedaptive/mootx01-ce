use crate::error::LocusKitError;
use crate::estate::Estate;
use engram_lib::morton_key::MortonKey;
use super::ChestRange;

impl Estate {
    /// The room's active chests with their low keys and live drawer counts,
    /// in key order. Empty for a room that has never been re-binned or does
    /// not exist. A read model: nothing here is stored beyond the chest
    /// node's name.
    pub fn chests_in(&self, wing: &str, room: &str) -> Result<Vec<ChestRange>, LocusKitError> {
        let room_node = match self.existing_room_node(wing, room)? {
            Some(r) => r,
            None => return Ok(Vec::new()),
        };
        let ns = self.node_store.as_ref().expect("existing_room_node found a room, so the node store exists");
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("chests_in: no storage".to_string())
        })?;
        let mut ranges = Vec::new();
        for chest in ns.active_chests(room_node.id)? {
            let low = MortonKey::from_hex(crate::node_store::NodeStore::chest_low_key_hex(&chest.display_name)).ok_or_else(|| {
                LocusKitError::InvalidContent(format!(
                    "chest {} under {wing}/{room} is not named by a placement key", chest.id
                ))
            })?;
            let count = storage
                .row_store()
                .count(
                    "drawers",
                    Some(&persistence_kit::predicate::StoragePredicate::And(vec![
                        crate::id_binding::id_eq(persistence_kit::types::Column::new("drawers", "parent_node_id"), &chest.id),
                        persistence_kit::predicate::StoragePredicate::IsNull(
                            persistence_kit::types::Column::new("drawers", "tombstonedAt"),
                        ),
                    ])),
                )
                .map_err(LocusKitError::Storage)?;
            ranges.push(ChestRange { chest_node_id: crate::drawer_fingerprint::uuid_text(&chest.id), low_key: low, count });
        }
        Ok(ranges)
    }

    /// The count of live (not tombstoned) drawers filed directly under one
    /// container, a room or a chest, by its id in either stored spelling: one
    /// indexed `COUNT`, the per-container figure `containers_in` reports,
    /// without listing the room's other containers.
    pub fn live_drawer_count(&self, container_node_id: &str) -> Result<usize, LocusKitError> {
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("live_drawer_count: no storage".to_string())
        })?;
        storage
            .row_store()
            .count(
                "drawers",
                Some(&persistence_kit::predicate::StoragePredicate::And(vec![
                    // The container id in either stored spelling (SPEC § ID binding).
                    crate::id_binding::text_id_eq(
                        persistence_kit::types::Column::new("drawers", "parent_node_id"), container_node_id),
                    persistence_kit::predicate::StoragePredicate::IsNull(
                        persistence_kit::types::Column::new("drawers", "tombstonedAt"),
                    ),
                ])),
            )
            .map_err(LocusKitError::Storage)
    }
}
