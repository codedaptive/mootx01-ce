// codechi:test rit
use crate::community::manager_lane::in_memory_verifier_store::InMemoryVerifierStore;
use crate::community::manager_lane::manager_lane_gate::ManagerLaneGate;
use crate::community::manager_lane::manager_lane_refusal::ManagerLaneRefusal;
use crate::community::manager_lane::manager_lane_test_support::*;
use crate::community::manager_lane::manager_lane_verifier_store::ManagerLaneVerifierStore;
use std::sync::Arc;

#[test]
fn short_random_draw_refuses_open_setup_window() {
    let clock = TestClock::new();
    let gate = ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(move || clock.now()), Arc::new(|n| vec![0; n.saturating_sub(1)]));
    assert_eq!(gate.open_setup_window().err(), Some(ManagerLaneRefusal::Unavailable));
}

#[test]
fn short_random_draw_refuses_gate_operations() {
    let store = Arc::new(InMemoryVerifierStore::default());
    store.save(verifier(PASSWORD)).unwrap();
    let clock = TestClock::new();
    let gate = ManagerLaneGate::new(store.clone(), 1,
        Arc::new(move || clock.now()), Arc::new(|n| vec![0; n.saturating_sub(1)]));
    assert_eq!(gate.start_exchange(&first_message()).err(), Some(ManagerLaneRefusal::Unavailable));

    let clock = TestClock::new();
    let gate = ManagerLaneGate::new(store, 1, Arc::new(move || clock.now()),
        Arc::new(|n| vec![3; if n == 32 { n - 1 } else { n }]));
    let first = gate.start_exchange(&first_message()).unwrap();
    let final_message = client_final(&first.server_first, PASSWORD);
    assert_eq!(gate.finish_exchange(&first.exchange, &final_message).err(), Some(ManagerLaneRefusal::Unavailable));
}

#[test]
fn setup_code_uses_each_byte_modulo_32() {
    let clock = TestClock::new();
    let gate = ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(move || clock.now()), Arc::new(|_| vec![0, 1, 31, 32, 33, 63, 254, 255, 10, 11]));
    assert_eq!(gate.open_setup_window().unwrap(), "01Z01ZYZAB");
}

#[test]
fn setup_window_expires_after_300_seconds() {
    let (gate, clock) = test_gate();
    let code = gate.open_setup_window().unwrap();
    let value = verifier(PASSWORD);
    clock.advance(300);
    assert_eq!(gate.set_verifier(Some(&code), &value.salt, 1, &value.stored_key, &value.server_key).err(),
        Some(ManagerLaneRefusal::NoSetupWindow));
}

#[test]
fn fifth_wrong_code_closes_window() {
    let (gate, clock) = test_gate();
    let code = gate.open_setup_window().unwrap();
    let value = verifier(PASSWORD);
    for _ in 0..5 {
        assert_eq!(gate.set_verifier(Some("wrong"), &value.salt, 1, &value.stored_key, &value.server_key).err(),
            Some(ManagerLaneRefusal::SetupCodeWrong));
    }
    clock.advance(30);
    assert_eq!(gate.set_verifier(Some(&code), &value.salt, 1, &value.stored_key, &value.server_key).err(),
        Some(ManagerLaneRefusal::NoSetupWindow));
}
