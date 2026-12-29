//! record_retrain_outcome.rs — records how an estate's basis retrain ended.
//!
//! It records whether the retrain completed (`last_reindex_completed`, which
//! `enqueue_owed_duties` reads) and, on completion, settles the retrain duty's
//! census (unless a census fold ran during the retrain). For a handle that is
//! no longer open it only drops the retrain's census cursor and records
//! nothing. Called by `reindex_corpus`. It is public for a host that runs the
//! retrain outside `reindex_corpus` to keep the coordinator free during a
//! long retrain; that host brackets the retrain with `basis_retrain_began`
//! and `basis_retrain_ended` and calls this between them.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Record the estate's last retrain outcome: `completed` false means a
    /// budget was reached and the serving basis kept (DEGRADED). A handle that
    /// is not open records neither the outcome nor a census change.
    pub fn record_retrain_outcome(&self, handle: &EstateHandle, completed: bool) {
        // The census cursor `basis_retrain_began` kept, taken on every call so
        // it never outlives this retrain.
        let entry = self.retrain_entry_census_cursors.borrow_mut().remove(handle);
        if self.estate_for(handle).is_err() {
            return;
        }
        self.last_reindex_completed.borrow_mut().insert(*handle, completed);
        if !completed {
            return;
        }
        // A census with no audit cursor yet is left fresh: its first fold
        // starts at that read and would not see writes made after this
        // retrain, so the retrain is counted then instead.
        let mut map = self.duty_census.borrow_mut();
        let Some(census) = map.get_mut(handle).filter(|census| census.cursor.is_some()) else {
            return;
        };
        // A cursor that moved since the retrain began means a fold ran during
        // it and may have folded writes the retrain never trained on: the
        // duty is left dirty, its count kept, and the next census counts it
        // fresh.
        if entry.is_some_and(|cursor| cursor != census.cursor) {
            census.dirty.insert(DutyKind::RetrainBasis);
            return;
        }
        census.counts.insert(DutyKind::RetrainBasis, 0);
        census.dirty.remove(&DutyKind::RetrainBasis);
    }
}
