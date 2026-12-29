use super::undecodable_verdict::undecodable_verdict;
use super::*;

pub(super) fn stored_row_is_undecodable(
    rows: &dyn RowStore,
    predicate: &StoragePredicate,
) -> Result<Option<bool>, LocusKitError> {
    let (full, skipped) = rows
        .query_skip_corrupt(T_DRAWERS, Some(predicate), &[], Some(1), None)
        .map_err(LocusKitError::Storage)?;
    undecodable_verdict(skipped, full.first().map(drawer_from_row))
}
