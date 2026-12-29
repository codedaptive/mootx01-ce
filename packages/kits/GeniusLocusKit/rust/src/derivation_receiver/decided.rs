//! `EstateCoordinator` receiver decision recording, and its test seam.

use crate::{EstateCoordinator, EstateHandle};
use crate::derivations::{DerivationDisposition, ReceiverAcceptanceDecision};

impl EstateCoordinator {
    /// Returns `decision`'s disposition, first keeping it as the estate's last
    /// receiver decision in test builds (`receiver_acceptance_decision`).
    pub(super) fn decided(&self, handle: &EstateHandle, decision: ReceiverAcceptanceDecision) -> DerivationDisposition {
        let disposition = decision.disposition;
        #[cfg(test)]
        self.receiver_acceptance_decisions.borrow_mut().insert(*handle, decision);
        #[cfg(not(test))]
        let _ = (handle, decision);
        disposition
    }

    /// Test seam: the gate that decided `handle`'s last receiver acceptance.
    #[cfg(test)]
    pub(crate) fn receiver_acceptance_decision(&self, handle: &EstateHandle) -> Option<ReceiverAcceptanceDecision> {
        self.receiver_acceptance_decisions.borrow().get(handle).cloned()
    }
}
