// codechi:test zut
use crate::resident::cycle_gate::CycleGate;

#[test]
fn dropping_the_only_admission_leaves_the_gate_idle() {
    let gate = CycleGate::new();
    gate.open();
    drop(gate.acquire().unwrap());
    let again = gate.acquire();
    assert!(again.is_some());
    assert_eq!(gate.waiting_count(), 0);
}
