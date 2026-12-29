use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::{set_duty_step_probe, DutyKind};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_790_000_200_000;

#[test]
fn duty_count_yields_to_search_chest_rebin_batch_gives_way() {
    let mut failures = Vec::new();
    for (stop_at, paid, remaining) in [(1, 0, 2), (2, 1, 1)] {
    let result = std::panic::catch_unwind(|| {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("count-yields-batch"), 0, 100).unwrap();
    let frames = (0..1000).map(|i| CaptureFrame::new(
        &format!("Project Falcon status note {i}: deploy to the staging cluster."),
        CaptureChannel::Typed, if i < 500 { "chest-a" } else { "chest-b" }, LatticeAnchor::udc("000"), "count-yields", "test-v1",
    )).collect();
    coord.capture_batch(&handle, frames, NOW).unwrap();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW + 60_000).unwrap(), 2);
    let audit_before = coord.estate_for(&handle).unwrap().audit_events(None, 4096).unwrap().len();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    set_duty_step_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == stop_at { *held.borrow_mut() = Some(gate.enter()); }
    })));
    assert_eq!(coord.run_chest_rebin_batch(&handle, 2, NOW + 120_000).unwrap(), paid, "stop at {stop_at}");
    assert_eq!(calls.get(), stop_at);
    if stop_at == 1 {
        assert_eq!(coord.estate_for(&handle).unwrap().audit_events(None, 4096).unwrap().len(), audit_before);
    }
    drop(ticket.borrow_mut().take());
    set_duty_step_probe(None);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW + 120_001).unwrap(), remaining);
    });
    set_duty_step_probe(None);
    if result.is_err() { failures.push(stop_at); }
    }
    assert!(failures.is_empty(), "failed probe calls: {failures:?}");
}
