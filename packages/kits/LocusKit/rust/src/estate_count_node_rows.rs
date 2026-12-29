//! The estate's total node-row count, for the composite topology-change
//! signature, so the governor can see node adds.

use crate::error::LocusKitError;

impl crate::estate::Estate {
    /// Count all rows in the `nodes` table, tombstoned ones included, via
    /// `COUNT(*)`, bypassing row-decode. Delegates to
    /// `DrawerStore::count_node_rows`.
    pub fn count_node_rows(&self) -> Result<usize, LocusKitError> {
        self.store.count_node_rows()
    }
}
