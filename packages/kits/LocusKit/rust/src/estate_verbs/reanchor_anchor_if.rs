use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Update a drawer's lattice anchor at the caller's instant, only when
    /// `validation` approves the current row.
    ///
    /// Forwards to `DrawerStore::reanchor_lattice_if`, which reads the drawer
    /// inside one serializable source transaction, calls `validation` with
    /// that row and the transaction's row store, and writes the new anchor
    /// with its audit event only when `validation` returns `true`. A `false`
    /// refuses with `LocusKitError::InvalidContent`; an absent row returns
    /// `LocusKitError::DrawerNotFound`; a backend without the guarded write
    /// fails closed with `LocusKitError::DatabaseUnavailable`.
    ///
    /// `now_millis` is epoch milliseconds: the audit event's HLC physical
    /// time. This verb reads no clock (LOCUSKIT_SPEC I-6).
    pub fn reanchor_anchor_if(&self, row_id: &str,
        to_lattice: crate::estate_types::LatticeAnchor, changed_by: &str,
        reason: &str, now_millis: i64, validation: &dyn Fn(&persistence_kit::StorageRow, &dyn persistence_kit::RowStore) -> Result<bool, persistence_kit::StorageError>)
        -> Result<(), LocusKitError> {
        self.store.reanchor_lattice_if(row_id, to_lattice, changed_by,
            reason, now_millis, validation)
    }
}
