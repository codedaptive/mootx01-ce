// dreaming_state_save_gate/dreaming_state_save_gate_impl.rs
//
// Inherent impl of `DreamingStateSaveGate`.

use super::DreamingStateSaveGate;
use crate::dreaming_cycle::{DreamingDaemonState, DreamingPolicyStore};

impl DreamingStateSaveGate {
    /// A gate that counts `loaded`, the state the caller loaded at start, as
    /// already written.
    pub fn seeded(loaded: Option<DreamingDaemonState>) -> Self {
        Self { last_saved: loaded }
    }

    /// Saves `state` unless it equals the last counted save. The save counts
    /// only when `store.load_daemon_state()` then returns exactly `state`;
    /// otherwise the next call with that state writes it again. Returns true
    /// when it called the store, which does not mean the write landed.
    pub fn save_if_changed(
        &mut self,
        store: &mut dyn DreamingPolicyStore,
        state: DreamingDaemonState,
    ) -> bool {
        if self.last_saved.as_ref() == Some(&state) {
            return false;
        }
        store.save_daemon_state(state.clone());
        if store.load_daemon_state().as_ref() == Some(&state) {
            self.last_saved = Some(state);
        }
        true
    }
}
