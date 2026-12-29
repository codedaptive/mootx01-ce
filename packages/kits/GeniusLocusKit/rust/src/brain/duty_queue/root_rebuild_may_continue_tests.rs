// codechi:test zut
use std::cell::Cell;
use std::rc::Rc;

use super::root_rebuild_may_continue::root_rebuild_may_continue;
use super::set_root_rebuild_step_probe;
use crate::brain::foreground_gate::ForegroundGate;

#[test]
fn root_rebuild_may_continue_rows() {
    for (name, busy, expected) in [("free", false, true), ("entered", true, false)] {
        let gate = ForegroundGate::default();
        let ticket = busy.then(|| gate.enter());
        let calls = Rc::new(Cell::new(0));
        let probe_calls = Rc::clone(&calls);
        set_root_rebuild_step_probe(Some(Box::new(move || probe_calls.set(probe_calls.get() + 1))));
        let first = root_rebuild_may_continue(&gate);
        let second = root_rebuild_may_continue(&gate);
        set_root_rebuild_step_probe(None);
        assert_eq!(first, expected, "{name}: first ask");
        assert_eq!(second, expected, "{name}: second ask");
        assert_eq!(calls.get(), 2, "{name}: probe calls");
        drop(ticket);
    }
}
