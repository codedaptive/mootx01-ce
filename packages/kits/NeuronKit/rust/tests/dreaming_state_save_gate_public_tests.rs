// codechi:test zit
use neuron_kit::dreaming_cycle::{DreamingDaemonState, DreamingPolicy, DreamingPolicyLoadError};
use neuron_kit::{
    DreamingPolicyStore, DreamingStateSaveGate,
};
use crate::dreaming_state_save_gate_test_support::state;

#[derive(Default)]
struct DroppingStore {
    stored: Option<DreamingDaemonState>,
    writes: usize,
}

impl DreamingPolicyStore for DroppingStore {
    fn try_load_policy(&self) -> Result<Option<DreamingPolicy>, DreamingPolicyLoadError> {
        Ok(None)
    }

    fn save_policy(&mut self, _policy: DreamingPolicy) {}

    fn load_daemon_state(&self) -> Option<DreamingDaemonState> {
        self.stored.clone()
    }

    fn save_daemon_state(&mut self, _state: DreamingDaemonState) {
        self.writes += 1;
    }
}

#[test]
fn seeded_state_is_already_counted_and_not_written() {
    let mut store = DroppingStore { stored: Some(state(1)), writes: 0 };
    let mut gate = DreamingStateSaveGate::seeded(store.load_daemon_state());

    assert!(!gate.save_if_changed(&mut store, state(1)));
    assert_eq!(store.writes, 0);
    assert_eq!(store.load_daemon_state(), Some(state(1)));
}

#[test]
fn dropped_write_is_retried_when_readback_differs() {
    let mut store = DroppingStore { stored: Some(state(1)), writes: 0 };
    let mut gate = DreamingStateSaveGate::seeded(None);

    assert!(gate.save_if_changed(&mut store, state(2)));
    assert!(gate.save_if_changed(&mut store, state(2)));
    assert_eq!(store.writes, 2);
    assert_eq!(store.load_daemon_state(), Some(state(1)));
}

#[test]
fn module_and_root_paths_name_the_same_debug_type() {
    let gate: neuron_kit::dreaming_state_save_gate::DreamingStateSaveGate =
        DreamingStateSaveGate::seeded(None);
    let gate: DreamingStateSaveGate = gate;

    assert!(format!("{gate:?}").starts_with("DreamingStateSaveGate"));
}
