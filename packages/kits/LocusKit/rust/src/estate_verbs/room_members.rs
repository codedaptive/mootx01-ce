use crate::error::LocusKitError;
use crate::estate::Estate;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::types::{Column, TypedValue};
use super::room_members_skipped_warning::room_members_skipped_warning;
use super::RoomMember;

impl Estate {
    /// The live drawers of one room and its active chests, projected (LOCUSKIT_SPEC.md "Projected room read").
    pub fn room_members(&self, wing: &str, room: &str) -> Result<Vec<RoomMember>, LocusKitError> {
        self.room_members_with(wing, room, &mut |w| eprintln!("{w}"))
    }

    pub(crate) fn room_members_with(
        &self,
        wing: &str,
        room: &str,
        warn: &mut dyn FnMut(&str),
    ) -> Result<Vec<RoomMember>, LocusKitError> {
        let room_node = match self.existing_room_node(wing, room)? {
            Some(r) => r,
            None => return Ok(Vec::new()),
        };
        let chests = match &self.node_store {
            Some(ns) => ns.active_chests(room_node.id)?,
            None => Vec::new(),
        };
        let mut containers: Vec<String> = std::iter::once(room_node.id)
            .chain(chests.iter().map(|c| c.id))
            .map(|id| crate::id_binding::id_key(&id.to_string()))
            .collect();
        containers.sort();
        containers.dedup();
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("room_members: no storage".to_string())
        })?;
        let row_store = storage.row_store();
        let order = [OrderClause::new(Column::new("drawers", "id"), OrderDirection::Ascending)];
        let mut members = Vec::new();
        let mut total_skipped = 0;
        for chunk in containers.chunks((persistence_kit::IN_LIST_CHUNK_SIZE / 2).max(1)) {
            let predicate = StoragePredicate::all(vec![
                crate::id_binding::text_id_in(Column::new("drawers", "parent_node_id"), chunk),
                StoragePredicate::IsNull(Column::new("drawers", "tombstonedAt")),
            ]);
            let (rows, skipped) = row_store
                .query_projected_skip_corrupt(
                    "drawers",
                    &["id", "parent_node_id", "adjectiveBitmap"],
                    Some(&predicate),
                    &order,
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            total_skipped += skipped;
            members.extend(rows.iter().map(|row| {
                let bitmap = match row.get("adjectiveBitmap") {
                    Some(TypedValue::Int(v)) | Some(TypedValue::Bitmap(v)) => *v,
                    _ => 0,
                };
                RoomMember {
                    drawer_id: crate::id_binding::storage_id_text(row.get("id")).unwrap_or_default(),
                    chest_id: crate::id_binding::id_key(
                        &crate::id_binding::storage_id_text(row.get("parent_node_id")).unwrap_or_default(),
                    ),
                    state: bitmap & 0x3F,
                    tier: (bitmap >> 6) & 0x3F,
                }
            }));
        }
        if let Some(warning) = room_members_skipped_warning(total_skipped) {
            warn(&warning);
        }
        members.sort_by(|a, b| crate::drawer_store_inmemory::room_read_id_cmp(&a.drawer_id, &b.drawer_id));
        Ok(members)
    }
}
