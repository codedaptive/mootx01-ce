use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;
use engram_lib::morton_key::MortonKey;
use super::ChestRange;
mod live_container_counts;

impl Estate {
    /// The room's containers with live drawer counts, in key order: its
    /// chests, and the room itself first (low key zero) when drawers are
    /// filed directly on it, which is every room never re-binned and, for a
    /// moment, a room a capture reached while a re-bin ran. The unit the
    /// anomaly sweep scores and the re-bin duty measures against
    /// `chest_placement::CAPACITY`. Empty for an absent or empty room.
    pub fn containers_in(&self, wing: &str, room: &str) -> Result<Vec<ChestRange>, LocusKitError> {
        let room_node = match self.existing_room_node(wing, room)? {
            Some(r) => r,
            None => return Ok(Vec::new()),
        };
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("containers_in: no storage".to_string())
        })?;
        let direct = storage
            .row_store()
            .count(
                "drawers",
                Some(&persistence_kit::predicate::StoragePredicate::And(vec![
                    crate::id_binding::id_eq(persistence_kit::types::Column::new("drawers", "parent_node_id"), &room_node.id),
                    persistence_kit::predicate::StoragePredicate::IsNull(
                        persistence_kit::types::Column::new("drawers", "tombstonedAt"),
                    ),
                ])),
            )
            .map_err(LocusKitError::Storage)?;
        let mut ranges = Vec::new();
        if direct > 0 {
            ranges.push(ChestRange { chest_node_id: crate::drawer_fingerprint::uuid_text(&room_node.id), low_key: MortonKey { words: [0; 8] }, count: direct });
        }
        ranges.extend(self.chests_in(wing, room)?);
        Ok(ranges)
    }

    /// The live drawers filed directly under one container, a room or a
    /// chest (spec § 12), in the room read's order: event time, content,
    /// then id (LOCUSKIT_SPEC 3.21.0). Ids compare case-insensitively
    /// (`room_read_id_cmp`), the rule `live_drawer_rows_parented_by` states.
    /// The per-container read the anomaly sweep scores.
    pub fn drawers_in_container(&self, container_node_id: &str) -> Result<Vec<Drawer>, LocusKitError> {
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("drawers_in_container: no storage".to_string())
        })?;
        let (rows, _skipped) = storage
            .row_store()
            .query_skip_corrupt(
                "drawers",
                Some(&persistence_kit::predicate::StoragePredicate::And(vec![
                    crate::id_binding::text_id_eq(persistence_kit::types::Column::new("drawers", "parent_node_id"), container_node_id),
                    persistence_kit::predicate::StoragePredicate::IsNull(
                        persistence_kit::types::Column::new("drawers", "tombstonedAt"),
                    ),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let mut drawers = crate::drawer_store_inmemory::decode_rows_skip_corrupt(&rows, "drawers_in_container")?;
        drawers.sort_by(|a, b| {
            a.event_time.cmp(&b.event_time).then_with(|| a.content.cmp(&b.content)).then_with(|| crate::drawer_store_inmemory::room_read_id_cmp(&a.id, &b.id))
        });
        Ok(drawers)
    }
}
