//! `EstateCoordinator::count_drawer_rows`: Count raw rows in the `drawers` table via `COUNT(*)`,
//! bypassing all row-decode logic.

use super::*;

impl EstateCoordinator {
    // MARK: - count_drawer_rows

    /// Count raw rows in the `drawers` table via `COUNT(*)`, bypassing all
    /// row-decode logic. Corrupt rows (e.g. a poison timestamp) are still
    /// counted. Used by the vault-export fail-loud path to distinguish
    /// "estate is genuinely empty" from "recall returned 0 because all rows
    /// are corrupt."
    pub fn count_drawer_rows(
        &self,
        handle: &EstateHandle,
    ) -> Result<usize, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate
            .count_drawer_rows()
            .map_err(|e| remap("countDrawerRows", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
