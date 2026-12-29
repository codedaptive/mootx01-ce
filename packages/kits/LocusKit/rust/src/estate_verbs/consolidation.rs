use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Atomic consolidation act (§ 3.2). Delegates to
    /// `DrawerStore::consolidate_transactionally`.
    pub fn consolidate_transactionally(
        &self,
        vague_drawer: &crate::drawer::Drawer,
        constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store
            .consolidate_transactionally(vague_drawer, constituent_ids, added_by, now)
    }

    /// Fold-in reconsolidation (§ 5.1). Delegates to
    /// `DrawerStore::fold_in_transactionally`.
    pub fn fold_in_transactionally(
        &self,
        vague_v2: &crate::drawer::Drawer,
        prior_vague_id: &str,
        enlarged_constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store.fold_in_transactionally(
            vague_v2,
            prior_vague_id,
            enlarged_constituent_ids,
            added_by,
            now,
        )
    }
}
