use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn facts_backfill_debt(&self, handle: &EstateHandle) -> usize {
        usize::from(self.facts_backfill_cursors.borrow().contains_key(handle))
    }
}
