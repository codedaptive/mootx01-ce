//! Test seam: replace an estate's dreaming-queue HLC generator, so a test can
//! stand it at the top of its range and watch a refused stamp. Compiled only
//! under `cfg(test)` or the `test-seams` feature.

use substrate_types::hlc::HLCGenerator;

use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// Opens the estate's dreaming queue if it is not open yet, then makes
    /// `hlc` the generator that stamps that queue's jobs. A stale handle (closed
    /// or never opened) has no queue, so nothing changes.
    pub fn set_dreaming_hlc_for_testing(&self, handle: &EstateHandle, hlc: HLCGenerator) {
        self.ensure_dreaming_queue(handle);
        if let Some((_, current)) = self.dreaming_queues.borrow_mut().get_mut(handle) {
            *current = hlc;
        }
    }
}
