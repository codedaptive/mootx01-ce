use std::collections::HashSet;

use super::subject_debt_order::subject_debt_order;
use super::*;

impl DrawerStoreCore {
    pub(super) fn skipped_subject_debt_ids(
        &self,
        debt: &StoragePredicate,
        limit: usize,
        returned: &[StorageRow],
    ) -> Result<Vec<String>, LocusKitError> {
        let returned: HashSet<String> = returned.iter().filter_map(|row| storage_id_text(row.get("id"))).collect();
        let (rows, _) = self
            .storage
            .row_store()
            .query_projected_skip_corrupt(T_DRAWERS, &["id"], Some(debt), &subject_debt_order(), Some(limit), None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows
            .iter()
            .filter_map(|row| storage_id_text(row.get("id")))
            .filter(|id| !returned.contains(id))
            .collect())
    }
}
