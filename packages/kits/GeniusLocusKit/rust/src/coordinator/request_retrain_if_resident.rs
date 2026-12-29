use super::*;
use crate::brain::duty_queue::{DutyKind, RetrainBasisReason};

impl EstateCoordinator {
    pub fn request_retrain_if_resident(&self, handle: &EstateHandle, now_millis: i64) -> bool {
        if self.serve_transport(handle) != ServeTransport::Resident {
            return false;
        }
        self.enqueue_retrain_basis(handle, RetrainBasisReason::CensusDebt, now_millis).is_ok_and(|sent| {
            sent || self.duty_queued.borrow().get(handle).is_some_and(|set| set.contains(&DutyKind::RetrainBasis))
        })
    }
}
