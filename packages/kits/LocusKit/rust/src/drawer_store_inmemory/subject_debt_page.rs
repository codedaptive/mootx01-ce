use super::decode_rows_collecting_corrupt::decode_rows_collecting_corrupt;
use super::subject_debt_order::subject_debt_order;
use super::*;

impl DrawerStoreCore {
    pub(super) fn subject_debt_page(
        &self,
        debt: &StoragePredicate,
        window: usize,
    ) -> Result<(Vec<Drawer>, Vec<String>, usize), LocusKitError> {
        let (rows, skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(T_DRAWERS, Some(debt), &subject_debt_order(), Some(window), None)
            .map_err(LocusKitError::Storage)?;
        let (drawers, mut undecodable_ids) = decode_rows_collecting_corrupt(&rows)?;
        if skipped > 0 {
            undecodable_ids.extend(self.skipped_subject_debt_ids(debt, window, &rows)?);
        }
        Ok((drawers, undecodable_ids, rows.len() + skipped))
    }
}
