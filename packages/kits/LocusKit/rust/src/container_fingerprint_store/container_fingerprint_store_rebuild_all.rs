use super::*;

impl ContainerFingerprintStore {
    /// Rebuild every container that holds an active drawer from the full
    /// active drawer set, so both OR and AND aggregates cover all active rows.
    /// Called on open to make an existing estate's aggregates complete and
    /// accurate.
    ///
    /// Rebuilds are the only writes that can raise an AND bit. This call
    /// corrects the stale under-approximation that a session's captures leave.
    ///
    /// `node_names` maps each drawer's `parent_node_id` to its resolved
    /// `(wing_name, room_name)` pair from the node tree. Drawers whose
    /// `parent_node_id` is absent from the map are skipped — the caller is
    /// responsible for resolving all active node IDs before invoking this.
    pub fn rebuild_all(
        &self,
        active_drawers: &[Drawer],
        node_names: &BTreeMap<String, (String, String)>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Group by (wing, room) resolved from the node tree.
        let mut by_container: BTreeMap<String, BTreeMap<String, Vec<&Drawer>>> = BTreeMap::new();
        for d in active_drawers {
            let (wing, room) = match node_names.get(&d.parent_node_id) {
                Some(names) => names,
                // Orphaned drawer: its parent node is missing from the tree.
                // It is skipped, not logged. Omitting it can leave a required
                // bit out of the aggregate and wrongly prune a container, so
                // the caller must resolve every active node id first.
                None => continue,
            };
            by_container
                .entry(wing.clone())
                .or_default()
                .entry(room.clone())
                .or_default()
                .push(d);
        }
        for (wing, rooms) in &by_container {
            for (room, drawers) in rooms {
                // Fold the grouped borrows directly. `by_container` holds
                // `&Drawer` into `active_drawers`, which the caller owns for
                // the whole call, so the fold needs no copy of its own.
                self.rebuild_room_from(wing, room, drawers.iter().copied(), now)?;
            }
        }
        // The wing roll-ups come from ONE read of every room row, grouped by
        // wing, instead of `roll_up_wing`'s own query once per wing. That query
        // scans the table each time, so open cost is wings × rows on a
        // many-wing estate.
        let predicate = StoragePredicate::Not(Box::new(StoragePredicate::Eq(
            Column::new(TABLE, "room"),
            TypedValue::Text(Self::WING_ROLLUP_ROOM.to_string()),
        )));
        let room_rows = self.storage.row_store()
            .query(TABLE, Some(&predicate), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let mut wing_acc: BTreeMap<String, ContainerFingerprint> = BTreeMap::new();
        for row in &room_rows {
            let Some(TypedValue::Text(wing)) = row.get("wing") else { continue };
            let acc = wing_acc.entry(wing.clone()).or_insert(ContainerFingerprint::ZERO);
            *acc = acc.merging(fingerprint_from_row(row));
        }
        for wing in by_container.keys() {
            self.put(wing, Self::WING_ROLLUP_ROOM, wing_acc.get(wing).copied().unwrap_or(ContainerFingerprint::ZERO), now)?;
        }
        Ok(())
    }
}
