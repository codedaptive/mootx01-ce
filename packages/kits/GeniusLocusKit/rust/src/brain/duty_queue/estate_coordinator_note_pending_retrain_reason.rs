use super::RetrainBasisReason;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn note_pending_retrain_reason(&self, handle: &EstateHandle, reason: RetrainBasisReason) {
        let mut reasons = self.pending_retrain_reasons.borrow_mut();
        let pending = reasons.entry(*handle).or_insert(reason);
        if reason == RetrainBasisReason::VocabularyDrift {
            *pending = reason;
        }
    }
}
