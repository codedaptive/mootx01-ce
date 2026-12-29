use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::{set_duty_step_probe, DutyKind};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_790_000_100_000;

fn estate(room_topics: bool) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("scope-give-way"), 0, 100).unwrap();
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    coord.inventory_snapshot_storage(&handle).unwrap().migrate(
        &corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration(),
    ).unwrap();
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    let frames = (0..3).map(|i| {
        let mut frame = CaptureFrame::new(format!("harbour ferry timetable document {i}"),
            CaptureChannel::Typed, "notes", LatticeAnchor::udc("100"), "scope-give-way", "test");
        frame.wing = Some("Harbour".into());
        frame
    }).collect();
    let drawers = coord.estate_for(&handle).unwrap().capture_batch(frames, NOW).unwrap();
    if room_topics {
        let corpus = coord.corpus_for(&handle).unwrap();
        for drawer in drawers { assert!(corpus.index_content(&drawer.id, NOW).unwrap()); }
        coord.estate_for(&handle).unwrap().rebin_room("Harbour", "notes", NOW).unwrap();
    }
    (coord, handle)
}

#[test]
fn room_topics_batch_gives_way_before_first_scope() {
    let result = std::panic::catch_unwind(|| {
        let (coord, handle) = estate(true);
        let kind = DutyKind::RoomTopics;
        coord.duty_debt_at(&handle, kind, NOW).unwrap();
        let owed = coord.duty_debt_at(&handle, kind, NOW).unwrap();
        assert!(!coord.duty_census(&handle).unwrap().dirty.contains(&kind));
        assert!(owed >= 1);
        assert!(!coord.duty_census(&handle).unwrap().owed_scopes[&kind].is_empty());
        let calls = Rc::new(Cell::new(0));
        let counted = calls.clone();
        let ticket = Rc::new(RefCell::new(None));
        let held = ticket.clone();
        let gate = coord.foreground_gate();
        set_duty_step_probe(Some(Box::new(move || {
            counted.set(counted.get() + 1);
            if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
        })));
        assert!(coord.run_room_topics_batch(&handle, 1, NOW).unwrap().is_empty());
        assert_eq!(calls.get(), 1);
        assert!(coord.duty_census(&handle).unwrap().dirty.contains(&kind));
        drop(ticket.borrow_mut().take());
        set_duty_step_probe(None);
        assert_eq!(coord.duty_debt_at(&handle, kind, NOW + 1).unwrap(), owed);
    });
    set_duty_step_probe(None);
    if let Err(error) = result { std::panic::resume_unwind(error); }
}

#[test]
fn wing_lexicon_batch_gives_way_before_first_scope() {
    let result = std::panic::catch_unwind(|| {
        let (mut coord, handle) = estate(false);
        let kind = DutyKind::WingLexicon;
        let owed = coord.duty_debt_at(&handle, kind, NOW).unwrap();
        assert!(owed >= 1);
        assert!(!coord.duty_census(&handle).unwrap().owed_scopes[&kind].is_empty());
        assert!(coord.enqueue_duty(&handle, kind, NOW).unwrap());
        let calls = Rc::new(Cell::new(0));
        let counted = calls.clone();
        let ticket = Rc::new(RefCell::new(None));
        let held = ticket.clone();
        let gate = coord.foreground_gate();
        set_duty_step_probe(Some(Box::new(move || {
            counted.set(counted.get() + 1);
            if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
        })));
        let report = coord.drain_duty(&handle, kind, NOW).unwrap();
        assert_eq!((report.jobs_run, report.units_paid), (1, 0));
        assert_eq!(calls.get(), 1);
        assert!(coord.duty_census(&handle).unwrap().dirty.contains(&kind));
        drop(ticket.borrow_mut().take());
        set_duty_step_probe(None);
        assert_eq!(coord.duty_debt_at(&handle, kind, NOW + 1).unwrap(), owed);
    });
    set_duty_step_probe(None);
    if let Err(error) = result { std::panic::resume_unwind(error); }
}
