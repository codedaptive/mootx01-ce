//! `EstateCoordinator::last_recall_read_counts`: The reads the last union-best recall on `handle`
//! made (the read-count contract's observation point), `None` before the first one.

use super::*;

impl EstateCoordinator {
    /// The reads the last union-best recall on `handle` made (the read-count
    /// contract's observation point), `None` before the first one.
    pub fn last_recall_read_counts(&self, handle: &EstateHandle) -> Option<crate::recall_fetch::RecallReadCounts> {
        self.last_recall_read_counts.borrow().get(handle).cloned()
    }
}
