use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_790_000_200_000;

fn fixture() -> (EstateCoordinator, EstateHandle, String) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("count-yields"), 0, 100).unwrap();
    let mut needle = String::new();
    for i in 0..200 {
        let content = if i == 0 { "uniquewombat" } else { "ordinary drawer" };
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, &format!("room-{i}"),
            LatticeAnchor::udc("000"), "count-yields", "test-v1");
        let drawer = coord.capture(&handle, frame, NOW).unwrap();
        if i == 0 { needle = drawer.id; }
    }
    (coord, handle, needle)
}

#[test]
fn duty_count_yields_to_search_busy_at_entry() {
    let (coord, handle, _) = fixture();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW).unwrap(), 0);
    let before = coord.duty_census(&handle).unwrap();
    coord.capture(&handle, CaptureFrame::new("a later capture", CaptureChannel::Typed, "room-0",
        LatticeAnchor::udc("000"), "count-yields", "test-v1"), NOW + 1).unwrap();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || counted.set(counted.get() + 1))));
    let ticket = coord.foreground_gate().enter();
    assert!(!coord.enqueue_duty(&handle, DutyKind::ChestRebin, NOW + 2).unwrap());
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW + 2).unwrap(), 0);
    let after = coord.duty_census(&handle).unwrap();
    assert_eq!(calls.get(), 0);
    assert_eq!(after.cursor, before.cursor);
    assert_eq!(after.readings.get(&DutyKind::ChestRebin).unwrap().at_millis, NOW);
    assert_eq!(after.counts.get(&DutyKind::ChestRebin), Some(&0));
    assert_eq!(after.dirty, before.dirty);
    drop(ticket);
    EstateCoordinator::set_duty_count_probe(None);
}

#[test]
fn duty_count_yields_to_search_chest_rebin() {
    let (coord, handle, needle) = fixture();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW).unwrap(), 0);
    coord.capture(&handle, CaptureFrame::new("a later capture", CaptureChannel::Typed, "room-0",
        LatticeAnchor::udc("000"), "count-yields", "test-v1"), NOW + 1).unwrap();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    assert!(!coord.enqueue_duty(&handle, DutyKind::ChestRebin, NOW + 2).unwrap());
    assert_eq!(calls.get(), 1);
    let census = coord.duty_census(&handle).unwrap();
    assert!(census.dirty.contains(&DutyKind::ChestRebin));
    assert_eq!(census.readings.get(&DutyKind::ChestRebin).unwrap().at_millis, NOW);
    assert_eq!(census.counts.get(&DutyKind::ChestRebin), Some(&0));
    let frame = RecallFrame::new(vec![Filter::Unconfirmed, Filter::ContentMatches("uniquewombat".into())]);
    let found = coord.recall(&handle, frame, NOW + 2).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, needle);
    assert!(coord.foreground_gate().is_busy());
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
}

#[test]
fn duty_count_yields_to_search_anomaly_sweep() {
    let (coord, handle, _) = fixture();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW + 2).unwrap(), 0);
    assert_eq!(calls.get(), 1);
    let census = coord.duty_census(&handle).unwrap();
    assert!(census.dirty.contains(&DutyKind::AnomalySweep));
    assert!(!census.readings.contains_key(&DutyKind::AnomalySweep));
    assert!(!census.counts.contains_key(&DutyKind::AnomalySweep));
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::AnomalySweep, NOW + 3).unwrap(), 200);
}

#[test]
fn duty_count_yields_to_search_anomaly_drain_listing_gives_way() {
    let (mut coord, handle, _) = fixture();
    assert!(coord.enqueue_duty(&handle, DutyKind::AnomalySweep, NOW + 1).unwrap());
    coord.capture(&handle, CaptureFrame::new("a later capture", CaptureChannel::Typed, "room-0",
        LatticeAnchor::udc("000"), "count-yields", "test-v1"), NOW + 2).unwrap();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    let entered = gate.clone();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        if held.borrow().is_none() { *held.borrow_mut() = Some(entered.enter()); }
    })));
    let work = match coord.claim_duty(&handle, DutyKind::AnomalySweep, NOW + 3).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let listing_gave_way = ticket.borrow().is_some();
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
    let output = work.run(&gate);
    let report = coord.commit_duty(&handle, output, NOW + 3).unwrap();
    let calm = coord.duty_census(&handle).unwrap().calm.contains_key(&DutyKind::AnomalySweep);
    for (name, holds) in [
        ("the owed listing gave way", listing_gave_way),
        ("the drain pays nothing", report.units_paid == 0 && !report.made_progress),
        ("no calm settle", !calm),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn duty_count_yields_to_search_room_topics() {
    let (mut coord, handle, _) = fixture();
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RoomTopics, NOW + 2).unwrap(), 0);
    assert_eq!(calls.get(), 1);
    let census = coord.duty_census(&handle).unwrap();
    assert!(census.dirty.contains(&DutyKind::RoomTopics));
    assert!(!census.readings.contains_key(&DutyKind::RoomTopics));
    assert!(!census.counts.contains_key(&DutyKind::RoomTopics));
    assert!(!census.owed_scopes.contains_key(&DutyKind::RoomTopics));
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RoomTopics, NOW + 3).unwrap(), 0);
}

#[test]
fn duty_count_yields_to_search_wing_lexicon() {
    let (mut coord, handle, _) = fixture();
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::WingLexicon, NOW + 2).unwrap(), 0);
    assert_eq!(calls.get(), 1);
    let census = coord.duty_census(&handle).unwrap();
    assert!(census.dirty.contains(&DutyKind::WingLexicon));
    assert!(!census.readings.contains_key(&DutyKind::WingLexicon));
    assert!(!census.counts.contains_key(&DutyKind::WingLexicon));
    assert!(!census.owed_scopes.contains_key(&DutyKind::WingLexicon));
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
}

#[test]
fn duty_count_yields_to_search_empty_chest_batch_keeps_census() {
    let (coord, handle, _) = fixture();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW + 1).unwrap(), 0);
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || counted.set(counted.get() + 1))));
    assert_eq!(coord.run_chest_rebin_batch(&handle, 1, NOW + 60_000).unwrap(), 0);
    assert_eq!(calls.get(), 0);
    let census = coord.duty_census(&handle).unwrap();
    assert!(!census.dirty.contains(&DutyKind::ChestRebin));
    assert_eq!(census.counts.get(&DutyKind::ChestRebin), Some(&0));
    EstateCoordinator::set_duty_count_probe(None);
}

#[test]
fn duty_count_yields_to_search_empty_drain_keeps_recall_generation() {
    let (mut coord, handle, _) = fixture();
    let before = coord.recall_generation(&handle);
    let report = coord.drain_duty(&handle, DutyKind::ChestRebin, NOW + 60_000).unwrap();
    assert_eq!(report.jobs_run, 0);
    assert_eq!(report.units_paid, 0);
    assert_eq!(coord.recall_generation(&handle), before);
}

#[test]
fn duty_count_yields_to_search_paying_drain_advances_recall_generation() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("count-yields-paying"), 0, 100).unwrap();
    let frames = (0..500).map(|i| CaptureFrame::new(
        &format!("Project Falcon status note {i}: deploy to the staging cluster."),
        CaptureChannel::Typed, "chest-duty", LatticeAnchor::udc("000"), "count-yields", "test-v1",
    )).collect();
    coord.capture_batch(&handle, frames, NOW).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::ChestRebin, NOW + 60_000).unwrap());
    let before = coord.recall_generation(&handle);
    let report = coord.drain_duty(&handle, DutyKind::ChestRebin, NOW + 120_000).unwrap();
    assert_eq!(report.units_paid, 1);
    assert!(coord.recall_generation(&handle) > before);
}
