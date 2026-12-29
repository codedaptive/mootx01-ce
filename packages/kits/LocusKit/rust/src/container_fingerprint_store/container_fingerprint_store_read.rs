use super::*;

impl ContainerFingerprintStore {
    /// The fingerprint for a container, or `None` if it has none yet.
    /// A `None` result means the caller must scan: an absent aggregate is
    /// not an empty one, and pruning against it would be unsound.
    pub fn get(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Option<ContainerFingerprint>, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = row_predicate(wing, room);
        let rows = row_store
            .query(TABLE, Some(&predicate), &[], Some(1), None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(fingerprint_from_row))
    }

    /// Every room-level container (room non-empty) with its fingerprint.
    /// Recall enumerates these to decide which containers to scan; the
    /// distillation sweep uses the `operational_and` field to skip rooms
    /// whose every drawer carries bit 19.
    pub fn room_level_entries(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::Not(Box::new(StoragePredicate::Eq(
            Column::new(TABLE, "room"),
            TypedValue::Text(Self::WING_ROLLUP_ROOM.to_string()),
        )));
        let order = [OrderClause::new(
            Column::new(TABLE, "wing"),
            OrderDirection::Ascending,
        )];
        let rows = row_store
            .query(TABLE, Some(&predicate), &order, None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows
            .iter()
            .map(|row| RoomLevelEntry {
                wing: string_value_of(row.get("wing")),
                room: string_value_of(row.get("room")),
                fingerprint: fingerprint_from_row(row),
            })
            .collect())
    }
}

fn string_value_of(v: Option<&TypedValue>) -> String {
    match v {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => String::new(),
    }
}
