//! `impl Tap` for the shadow mutation rig: the row log's record, length and
//! count of commit-worker calls, which the rig's `TapRows` writes and the
//! tests read.

use super::on_worker::on_worker;
use super::shadow_mutation_rig::Tap;

impl Tap {
    pub(super) fn record(&self) {
        self.log.lock().expect("log lock").push(on_worker());
    }

    pub(crate) fn len(&self) -> usize {
        self.log.lock().expect("log lock").len()
    }

    /// Row calls in log positions `from..to` made by the commit worker.
    pub(crate) fn worker_io_between(&self, from: usize, to: usize) -> usize {
        self.log.lock().expect("log lock")[from..to].iter().filter(|worker| **worker).count()
    }
}
