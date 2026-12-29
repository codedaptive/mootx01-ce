// dreaming_state_save_gate/dreaming_state_save_gate_load_seeded.rs
//
// `DreamingStateSaveGate::load_seeded`: one load of the daemon state that both
// seeds the gate and is handed back for the caller to restore its daemon from.

use super::DreamingStateSaveGate;
use crate::dreaming_cycle::{DreamingDaemonState, DreamingPolicyStore};

impl DreamingStateSaveGate {
    /// Loads the daemon state from `store` once and returns a gate seeded with
    /// it (that state counts as written) and the loaded state, so the caller
    /// can restore its daemon from it.
    pub fn load_seeded(store: &dyn DreamingPolicyStore) -> (Self, Option<DreamingDaemonState>) {
        let loaded = store.load_daemon_state();
        (Self::seeded(loaded.clone()), loaded)
    }
}
