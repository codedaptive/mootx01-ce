// brain/duty_census/estate_coordinator_batches.rs — the coordinator's census
// updates after a duty batch ran or paid.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// A batch of `kind` ran on `handle`: its next count is taken fresh. A handle
    /// that is not open gets no census.
    pub fn duty_batch_ran(&self, handle: &EstateHandle, kind: DutyKind) {
        if self.estate_for(handle).is_err() { return; }
        self.duty_census.borrow_mut().entry(*handle).or_default().dirty.insert(kind);
    }

    /// A full batch of `kind` paid `units` on `handle` and more is owed: the cached count drops
    /// by `units` instead of being taken again. Taken fresh instead when the kind is already
    /// dirty, has no count, or the drop would reach zero, so the drain never stops on a count it
    /// subtracted down rather than measured. A handle that is not open gets no census.
    pub fn duty_batch_paid(&self, handle: &EstateHandle, kind: DutyKind, units: usize) {
        if self.estate_for(handle).is_err() { return; }
        let mut map = self.duty_census.borrow_mut();
        let census = map.entry(*handle).or_default();
        match census.counts.get(&kind).copied() {
            Some(count) if !census.dirty.contains(&kind) && count > units => { census.counts.insert(kind, count - units); }
            _ => { census.dirty.insert(kind); }
        }
    }
}
