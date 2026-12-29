use super::*;

impl ContainerFingerprintStore {
    /// Recompute a room's OR and AND from its active drawers and replace
    /// the stored row. Use after withdrawals or expunges, or to backfill.
    ///
    /// For each drawer, the `operational_bitmap` is used both in the OR fold
    /// (via `merging`) and in the AND fold (via `operational_and` field).
    /// The AND starts at -1 (identity) and is narrowed to the true AND of
    /// all drawers. A rebuild is the only write that can raise an AND bit.
    pub fn rebuild_room(
        &self,
        wing: &str,
        room: &str,
        active_drawers: &[Drawer],
        now: i64,
    ) -> Result<ContainerFingerprint, LocusKitError> {
        self.rebuild_room_from(wing, room, active_drawers, now)
    }

    /// `rebuild_room` over any borrowing iterator of drawers.
    ///
    /// The fold only ever reads three bitmap fields per drawer, so it needs
    /// nothing more than a shared reference. Taking `IntoIterator<Item = &Drawer>`
    /// lets [`rebuild_all`](Self::rebuild_all) — which has already grouped the
    /// active set into `Vec<&Drawer>` buckets and therefore owns no drawers of
    /// its own — fold its borrows directly instead of cloning each room's
    /// drawers into a temporary `Vec<Drawer>` first.
    ///
    /// [`rebuild_room`](Self::rebuild_room) keeps its `&[Drawer]` signature.
    pub(super) fn rebuild_room_from<'a, I>(
        &self,
        wing: &str,
        room: &str,
        active_drawers: I,
        now: i64,
    ) -> Result<ContainerFingerprint, LocusKitError>
    where
        I: IntoIterator<Item = &'a Drawer>,
    {
        let mut acc = ContainerFingerprint::ZERO;
        for d in active_drawers {
            acc = acc.merging(ContainerFingerprint::new_with_and(
                d.adjective_bitmap,
                d.operational_bitmap,
                d.provenance,
                d.operational_bitmap,
            ));
        }
        self.put(wing, room, acc, now)?;
        Ok(acc)
    }

    /// Recompute a wing-level row as the OR/AND of its room-level rows.
    /// The room rows already carry the correct `operational_and`; this
    /// folds them into the wing rollup via `merging` (which ANDs them).
    pub fn roll_up_wing(
        &self,
        wing: &str,
        now: i64,
    ) -> Result<ContainerFingerprint, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new(TABLE, "wing"),
                TypedValue::Text(wing.to_string()),
            ),
            StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new(TABLE, "room"),
                TypedValue::Text(Self::WING_ROLLUP_ROOM.to_string()),
            ))),
        ]);
        let rows = row_store
            .query(TABLE, Some(&predicate), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let mut acc = ContainerFingerprint::ZERO;
        for row in &rows {
            acc = acc.merging(fingerprint_from_row(row));
        }
        self.put(wing, Self::WING_ROLLUP_ROOM, acc, now)?;
        Ok(acc)
    }
}
