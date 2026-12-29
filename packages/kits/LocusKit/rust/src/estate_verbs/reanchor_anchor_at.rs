use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Update a drawer's lattice anchor at the caller's instant, with an
    /// explicit audit identity and reason rather than the generic estate-owner
    /// attribution that `reanchor_at` stamps. An automated caller, such as an
    /// MCP tool applying a bulk repair, uses this to put its own identity and
    /// reason into the audit trail.
    ///
    /// An absent row returns `LocusKitError::DrawerNotFound`. The write goes
    /// through `DrawerStore::reanchor_gated` with only the lattice anchor set.
    ///
    /// `now` is epoch milliseconds, passed straight to the audit event's HLC:
    /// the same contract `reanchor_at` takes its `now` under. This verb reads
    /// no clock; `reanchor_gated` also passes `now` to the source-mutation
    /// observer through its `source_transaction`.
    pub fn reanchor_anchor_at(
        &self,
        row_id: &str,
        to_lattice: crate::estate_types::LatticeAnchor,
        changed_by: &str,
        reason: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        if self.store.get_drawer(row_id)?.is_none() {
            return Err(LocusKitError::DrawerNotFound {
                id: row_id.to_string(),
            });
        }
        self.store.reanchor_gated(
            row_id,
            None,
            None,
            Some(to_lattice),
            changed_by,
            Some(reason),
            now,
        )
    }
}
