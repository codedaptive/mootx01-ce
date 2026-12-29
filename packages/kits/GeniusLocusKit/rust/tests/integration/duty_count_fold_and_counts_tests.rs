use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use genius_locus_kit::{brain::duty_queue::DutyKind, lattice_scoring::LatticeScorerActivation,
    lattice_suggestion_adapter::LatticeScorePolicy, EstateCoordinator};
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

#[test]
fn anomaly_sweep_fold_gives_way() {
    let now = 1_790_000_200_000;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("fold-gives-way"), 0, 100).unwrap();
    for room in ["initial-a", "initial-b"] {
        coord.capture(&handle, CaptureFrame::new("initial", CaptureChannel::Typed, room,
            LatticeAnchor::udc("000"), "fold-gives-way", "test"), now).unwrap();
    }
    let initial = coord.anomaly_sweep_owed_containers(&handle, now + 1).unwrap().unwrap();
    assert_eq!(initial.len(), 2);
    for room in ["later-a", "later-b"] {
        coord.capture(&handle, CaptureFrame::new("later", CaptureChannel::Typed, room,
            LatticeAnchor::udc("000"), "fold-gives-way", "test"), now + 2).unwrap();
    }
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 2 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let interrupted = coord.anomaly_sweep_owed_containers(&handle, now + 3).unwrap();
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
    assert!(interrupted.is_none());
    assert_eq!(calls.get(), 2);
    let recovered = coord.anomaly_sweep_owed_containers(&handle, now + 4).unwrap().unwrap();
    assert_eq!(recovered.len(), 4);
    for container in initial { assert!(recovered.contains(&container)); }
}

#[test]
fn lattice_score_count_gives_way() {
    let (mut coord, handle, _) = crate::fact_extraction_off_support::estate();
    crate::fact_extraction_off_support::capture(&mut coord, &handle);
    let catalog = LatticeLabelCatalog::new("fact-off-catalog", &"a".repeat(64), "en", 1,
        vec![LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()])]);
    let policy = LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(), policy_revision: "v1".into(),
        quality_ranks: BTreeMap::from([("test".into(), 1)]), minimum_score_by_profile: BTreeMap::from([("test".into(), 0.85)]) };
    coord.activate_lattice_scorer(&handle, LatticeScorerActivation {
        scorer: Arc::new(crate::lattice_off_fixture::Scorer), catalog, policy,
    }).unwrap();
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let now = crate::fact_extraction_off_support::NOW;
    let interrupted = coord.duty_debt_at(&handle, DutyKind::LatticeScore, now).unwrap();
    drop(ticket.borrow_mut().take());
    EstateCoordinator::set_duty_count_probe(None);
    assert_eq!(interrupted, 0);
    assert_eq!(calls.get(), 1);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::LatticeScore, now + 1).unwrap(), 1);
}
