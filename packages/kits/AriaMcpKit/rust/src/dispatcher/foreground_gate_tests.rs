// codechi:test zit
use super::Dispatcher;
use crate::estate_registry::EstateRegistry;
use std::sync::PoisonError;

#[test]
fn foreground_gate_is_the_registry_coordinators_gate() {
    let registry = EstateRegistry::new_inmemory();
    let gate = registry.coord.lock().unwrap_or_else(PoisonError::into_inner).foreground_gate();
    let dispatcher = Dispatcher::new(registry, "test", "1", "test", None);
    let ticket = dispatcher.foreground_gate().enter();
    assert!(gate.is_busy());
    ticket.leave(1_700_000_000_456);
    assert!(!gate.is_busy());
    assert_eq!(gate.last_left_millis(), Some(1_700_000_000_456));
}
