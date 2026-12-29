use genius_locus_kit::{EstateCoordinator, ForegroundGate};
use queuekit::QueueClaimGate;

#[test]
fn foreground_gate_may_claim_only_when_idle() {
    let gate = ForegroundGate::default();
    for (entered, dropped, expected) in [(0, 0, true), (1, 0, false), (1, 1, true), (2, 1, false)] {
        let mut tickets: Vec<_> = (0..entered).map(|_| gate.enter()).collect();
        tickets.truncate(entered - dropped);
        assert_eq!(gate.may_claim(), expected, "{entered} entered, {dropped} dropped");
    }
}

#[test]
fn foreground_gate_is_busy_while_a_ticket_is_held() {
    let gate = ForegroundGate::default();
    let shared = gate.clone();
    let mut rows = vec![("a new gate is idle", gate.is_busy(), false)];
    let first = gate.enter();
    let second = shared.enter();
    rows.push(("two tickets held", gate.is_busy(), true));
    drop(first);
    rows.push(("one ticket still held through the clone", shared.is_busy(), true));
    drop(second);
    rows.push(("every ticket dropped", gate.is_busy(), false));
    let coord = EstateCoordinator::new();
    let ticket = coord.foreground_gate().enter();
    rows.push(("the coordinator's gates share one count", coord.foreground_gate().is_busy(), true));
    drop(ticket);
    rows.push(("the coordinator's ticket released", coord.foreground_gate().is_busy(), false));
    for (row, busy, expected) in rows {
        assert_eq!(busy, expected, "{row}");
    }
}

#[test]
fn foreground_ticket_leave_stamps_the_latest_time() {
    let gate = ForegroundGate::default();
    let shared = gate.clone();
    let mut rows = vec![("a new gate has no last-left time", gate.last_left_millis(), None)];
    drop(gate.enter());
    rows.push(("a dropped ticket stamps nothing", gate.last_left_millis(), None));
    let held = gate.enter();
    gate.enter().leave(5_000);
    rows.push(("a ticket left at 5 s", shared.last_left_millis(), Some(5_000)));
    shared.enter().leave(3_000);
    rows.push(("an earlier leave keeps the later time", gate.last_left_millis(), Some(5_000)));
    shared.enter().leave(9_000);
    rows.push(("a later leave through a clone moves it", gate.last_left_millis(), Some(9_000)));
    for (row, left, expected) in rows {
        assert_eq!(left, expected, "{row}");
    }
    assert!(gate.is_busy(), "a held ticket keeps the gate busy after others leave");
    held.leave(10_000);
    assert!(!gate.is_busy(), "leave releases the ticket");
}
