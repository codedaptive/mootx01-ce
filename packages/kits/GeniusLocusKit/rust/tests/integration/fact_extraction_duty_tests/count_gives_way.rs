use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateCoordinator;
use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

#[test]
fn fact_extraction_work_status_gives_way_inside_source_walk() {
    let (mut coord, handle, _) = open();
    coord.activate_fact_extractor(Arc::new(FakeExtractor {
        spec: spec(), empty: true, grounded: true,
    }), "count", &handle).unwrap();
    capture(&coord, &handle, SOURCE);
    assert!(coord.fact_extraction_work_status_until_for_testing(&handle, NOW, &|| false).unwrap().is_none());
    let kind = DutyKind::FactExtraction;
    let census = coord.duty_census(&handle).unwrap();
    assert!(census.dirty.contains(&kind));
    assert!(!census.counts.contains_key(&kind));
    assert!(!census.readings.contains_key(&kind));
}

#[test]
fn fact_extraction_count_gives_way_inside_source_walk() {
    let result = std::panic::catch_unwind(|| {
        let (mut coord, handle, _) = open();
        coord.activate_fact_extractor(Arc::new(FakeExtractor {
            spec: spec(), empty: true, grounded: true,
        }), "count", &handle).unwrap();
        capture(&coord, &handle, SOURCE);
        let calls = Rc::new(Cell::new(0));
        let counted = calls.clone();
        let ticket = Rc::new(RefCell::new(None));
        let held = ticket.clone();
        let gate = coord.foreground_gate();
        EstateCoordinator::set_duty_count_probe(Some(Box::new(move || {
            counted.set(counted.get() + 1);
            if counted.get() == 1 { *held.borrow_mut() = Some(gate.enter()); }
        })));
        let kind = DutyKind::FactExtraction;
        assert_eq!(coord.duty_debt_at(&handle, kind, NOW).unwrap(), 0);
        assert_eq!(calls.get(), 1);
        let census = coord.duty_census(&handle).unwrap();
        assert!(census.dirty.contains(&kind));
        assert!(!census.counts.contains_key(&kind));
        assert!(!census.readings.contains_key(&kind));
        drop(ticket.borrow_mut().take());
        EstateCoordinator::set_duty_count_probe(None);
        assert!(coord.duty_debt_at(&handle, kind, NOW + 1).unwrap() >= 1);
    });
    EstateCoordinator::set_duty_count_probe(None);
    if let Err(error) = result { std::panic::resume_unwind(error); }
}
