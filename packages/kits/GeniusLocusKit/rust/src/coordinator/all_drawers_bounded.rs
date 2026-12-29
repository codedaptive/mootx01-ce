//! `EstateCoordinator::all_drawers_bounded`: Up to `limit` drawers in the estate (including
//! tombstoned rows), in `(eventTime, content, id)` ascending order.

use super::*;

impl EstateCoordinator {
    // MARK: - all_drawers_bounded

    /// Up to `limit` drawers in the estate (including tombstoned rows), in
    /// `(eventTime, content, id)` ascending order. The bounded counterpart to
    /// `all_drawers`: the LIMIT is applied at the storage tier (O(limit) I/O),
    /// so the maintenance reader's health scan reads a bounded slice instead
    /// of the full corpus. `None` reads everything, identical to `all_drawers`.
    /// Delegates to `Estate::all_drawers_bounded`.
    ///
    /// B-10a: internal read — no trace_limit is set, no recall-trace rows are
    /// written.
    pub fn all_drawers_bounded(
        &self,
        handle: &EstateHandle,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .all_drawers_bounded(limit)
            .map_err(|e| remap("allDrawers", "", e).into())
    }
}
