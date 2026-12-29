use neuron_kit::{DreamingPolicyStore, DreamingStateSaveGate, InMemoryDreamingPolicyStore};
use crate::dreaming_state_save_gate_test_support::state;

#[test]
fn unseeded_save_writes_and_equal_state_is_skipped() {
    let mut store = InMemoryDreamingPolicyStore::new(None);
    let mut gate = DreamingStateSaveGate::seeded(None);

    assert!(gate.save_if_changed(&mut store, state(1)));
    assert_eq!(store.load_daemon_state(), Some(state(1)));
    assert!(!gate.save_if_changed(&mut store, state(1)));
    assert_eq!(store.load_daemon_state(), Some(state(1)));
}

#[test]
fn changed_state_is_written_after_a_counted_save() {
    let mut store = InMemoryDreamingPolicyStore::new(None);
    let mut gate = DreamingStateSaveGate::seeded(None);

    assert!(gate.save_if_changed(&mut store, state(1)));
    assert!(gate.save_if_changed(&mut store, state(2)));
    assert_eq!(store.load_daemon_state(), Some(state(2)));
    assert!(!gate.save_if_changed(&mut store, state(2)));
}

