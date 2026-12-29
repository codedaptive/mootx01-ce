//! `DrawerStoreCore::recomputed_fingerprint`.
use super::*;

impl DrawerStoreCore {
    /// Reads the current drawer row, applies `patch` to the decoded
    /// `Drawer` (the field(s) a caller is about to write), and returns the
    /// resulting `content_fingerprint` as a ready-to-insert `TypedValue`.
    ///
    /// Called by every mutation path that writes to the `drawers` table,
    /// so the merged value can be folded into the SAME `update`/`insert`
    /// call the mutation already makes: one row write, not a separate
    /// read-modify-write pass. The value is computed from data already in
    /// hand, so `content_fingerprint` never drifts from the row it summarizes.
    ///
    /// Deliberately called unconditionally after *every* `drawers` write in
    /// the `drawer_store_inmemory` tree, even ones that only touch non-fingerprint columns (e.g.
    /// `content`, `tombstonedAt`). A blanket rule is safer than a per-site
    /// "does this field affect the fingerprint" judgment call.
    pub(super) fn recomputed_fingerprint(
        &self,
        drawer_id: &str,
        patch: impl FnOnce(&mut Drawer),
    ) -> Result<TypedValue, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_DRAWERS,
                Some(&text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id)),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let row = preferred_row(&rows, "id", drawer_id).ok_or_else(|| LocusKitError::DrawerNotFound {
            id: drawer_id.to_string(),
        })?;
        let mut drawer = drawer_from_row(row)?;
        patch(&mut drawer);
        let families = estate_families(&self.estate_uuid);
        Ok(TypedValue::Blob(
            families.fingerprint(&drawer).wire_bytes().to_vec(),
        ))
    }
}
