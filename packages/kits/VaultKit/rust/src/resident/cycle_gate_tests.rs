// codechi:test zut
use crate::resident::cycle_gate::CycleGate;

#[test]
fn new_gate_refuses_acquisition() {
    let gate = CycleGate::new();
    assert!(gate.acquire().is_none());
}

#[test]
fn open_idle_gate_admits() {
    let gate = CycleGate::new();
    gate.open();
    assert!(gate.acquire().is_some());
}

#[test]
fn closed_then_reopened_idle_gate_admits() {
    let gate = CycleGate::new();
    gate.open();
    let holder = gate.acquire().unwrap();
    gate.close();
    drop(holder);
    gate.open();
    assert!(gate.acquire().is_some());
}
