//! Chest and room node id lookups.
use super::*;

impl DrawerStoreCore {
    /// The active chest nodes (depth 3) under any of `room_ids`, in id order,
    /// in one query per `IN_LIST_CHUNK_SIZE` rooms. A room's subtree is the
    /// room plus these; every room-set read joins drawers on both (ADR-026,
    /// spec § 12).
    pub(super) fn chest_node_ids_in_rooms(&self, room_ids: &[String]) -> Result<Vec<String>, LocusKitError> {
        if room_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Each room id in both stored spellings (LOCUSKIT_SPEC § ID binding).
        let room_values = id_spelling_values(room_ids);
        let chest_filter = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new(T_NODES, "depth"), TypedValue::Int(3)),
            StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
        ]);
        // IN_LIST_CHUNK_SIZE rooms per statement: a wing can hold more rooms
        // than one statement binds.
        let rows = persistence_kit::query_in_chunks(
            &*self.storage.row_store(),
            T_NODES,
            &Column::new(T_NODES, "parent_id"),
            &room_values,
            Some(&chest_filter),
        )
        .map_err(LocusKitError::Storage)?;
        let mut ids: Vec<String> = rows.iter().map(|r| string_value_of(r.get("id"))).collect();
        ids.sort();
        Ok(ids)
    }

    pub(super) fn chest_node_ids_in_room(&self, room_id: &str) -> Result<Vec<String>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    text_id_eq(Column::new(T_NODES, "parent_id"), room_id),
                    StoragePredicate::Eq(Column::new(T_NODES, "depth"), TypedValue::Int(3)),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let mut ids: Vec<String> = rows.iter().map(|r| string_value_of(r.get("id"))).collect();
        ids.sort();
        Ok(ids)
    }

    /// Find a specific room node by wing name + room name.
    /// Returns the room node ID, or None if the pair doesn't exist.
    pub(super) fn room_node_id(&self, wing: &str, room: &str) -> Result<Option<String>, LocusKitError> {
        let wing_lookup = Node::normalize_lookup_name(wing);
        let row_store = self.storage.row_store();
        let wing_rows = row_store
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "lookup_name"),
                        TypedValue::Text(wing_lookup),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(1),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let wing_id = match wing_rows.first() {
            Some(row) => string_value_of(row.get("id")),
            None => return Ok(None),
        };
        let room_lookup = Node::normalize_lookup_name(room);
        let room_rows = row_store
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    text_id_eq(Column::new(T_NODES, "parent_id"), &wing_id),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "lookup_name"),
                        TypedValue::Text(room_lookup),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(2),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(room_rows.first().map(|r| string_value_of(r.get("id"))))
    }
}
