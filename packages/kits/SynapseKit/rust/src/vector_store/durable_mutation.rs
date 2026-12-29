//! `DurableMutation`: covers one durable write and its mirror.

use super::*;

/// Covers the durable write and its mirror, including early-error exits.
pub(super) struct DurableMutation<'a> {
    pub(super) state: &'a Mutex<HotState>,
    pub(super) finished: &'a Condvar,
    /// `HotState::store_revision` just after this mutation opened. The batch
    /// mirror compares it at its lock section: equal, with this mutation the
    /// only one open, means nothing else changed the store meanwhile.
    pub(super) revision: u64,
}

impl Drop for DurableMutation<'_> {
    fn drop(&mut self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.store_revision = state.store_revision.wrapping_add(1);
        state.mutations_open -= 1;
        self.finished.notify_all();
    }
}
