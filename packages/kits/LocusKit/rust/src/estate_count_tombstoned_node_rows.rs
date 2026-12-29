//! The estate's tombstoned node-row count, for the composite topology-change
//! signature, so the governor can see node tombstones.

use crate::error::LocusKitError;

impl crate::estate::Estate {
    /// Count the tombstoned (lifecycle 1) rows in the `nodes` table via
    /// `COUNT(*)`, bypassing row-decode. Delegates to
    /// `DrawerStore::count_tombstoned_node_rows`.
    pub fn count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError> {
        self.store.count_tombstoned_node_rows()
    }
}
