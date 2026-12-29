use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateCoordinator;
use crate::span_encoder_lane_guard_support::{fact_debt, fact_rows, file_named_fact, span_debt, stored_fact};
use crate::span_encoder_lane_support::{EstateStores, ScriptedSpanEncoder, FAKE_MODEL_ID, NOW};

#[test]
fn busy_at_start_writes_nothing() {
    let mut coord = EstateCoordinator::new();
    let h = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&h).unwrap();
    for i in 1..=3 { file_named_fact(&coord, &h, &format!("fact-{i:02}")); }
    let ticket = coord.foreground_gate().enter();
    let result = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();

    assert_eq!(result.encoded, 0);
    assert!(result.gave_way);
    assert_eq!(fact_debt(&coord, &h), 3);
    for i in 1..=3 {
        let id = format!("fact-{i:02}");
        assert!(fact_rows(&store, &id, FAKE_MODEL_ID).is_empty());
        assert!(!stored_fact(&coord, &h, &id).is_fact_vectors_indexed());
    }
    drop(ticket);
    file_named_fact(&coord, &h, "fact-04");
    let next = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 1, NOW).unwrap();
    assert_eq!(next.encoded, 1);
    assert_eq!(fact_rows(&store, "fact-01", FAKE_MODEL_ID).len(), 2);
    assert!(fact_rows(&store, "fact-04", FAKE_MODEL_ID).is_empty());
}
#[test]
fn busy_with_nothing_owed_does_not_give_way() {
    let mut coord = EstateCoordinator::new();
    let h = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&h).unwrap();
    assert_eq!(fact_debt(&coord, &h), 0);
    let ticket = coord.foreground_gate().enter();
    let result = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();
    assert_eq!(result.encoded, 0);
    assert!(!result.gave_way);
    drop(ticket);
}
#[test]
fn busy_between_chunks_stops_after_that_chunk() {
    let mut coord = EstateCoordinator::new();
    let h = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&h).unwrap();
    for i in 1..=10 { file_named_fact(&coord, &h, &format!("fact-{i:02}")); }
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_fact_write_chunk_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 2 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let result = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();
    EstateCoordinator::set_fact_write_chunk_probe(None);

    assert_eq!(calls.get(), 2);
    assert_eq!(result.encoded, 8);
    assert!(result.gave_way);
    assert_eq!(fact_debt(&coord, &h), 2);
    for i in 1..=10 {
        let id = format!("fact-{i:02}");
        assert_eq!(fact_rows(&store, &id, FAKE_MODEL_ID).len(), if i <= 8 { 2 } else { 0 });
        assert_eq!(stored_fact(&coord, &h, &id).is_fact_vectors_indexed(), i <= 8);
    }
    drop(ticket.borrow_mut().take());
}
#[test]
fn owed_facts_stay_owed() {
    let mut coord = EstateCoordinator::new();
    let h = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&h).unwrap();
    for i in 1..=10 { file_named_fact(&coord, &h, &format!("fact-{i:02}")); }
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_fact_write_chunk_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 2 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let first = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();
    EstateCoordinator::set_fact_write_chunk_probe(None);
    drop(ticket.borrow_mut().take());
    assert_eq!(first.encoded, 8);
    assert!(first.gave_way);
    assert_eq!(fact_debt(&coord, &h), 2);

    file_named_fact(&coord, &h, "fact-00");
    let next = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 1, NOW).unwrap();
    assert_eq!(next.encoded, 1);
    assert!(!next.gave_way);
    assert_eq!(fact_rows(&store, "fact-09", FAKE_MODEL_ID).len(), 2);
    assert!(fact_rows(&store, "fact-00", FAKE_MODEL_ID).is_empty());
    assert!(fact_rows(&store, "fact-10", FAKE_MODEL_ID).is_empty());

    let next = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();
    assert_eq!(next.encoded, 1);
    assert!(!next.gave_way);
    assert_eq!(fact_rows(&store, "fact-10", FAKE_MODEL_ID).len(), 2);
    let wrapped = coord.run_fact_vector_batch(&h, Some(&ScriptedSpanEncoder::live()), &store, 16, NOW).unwrap();
    assert_eq!(wrapped.encoded, 1);
    assert!(!wrapped.gave_way);
    assert_eq!(fact_rows(&store, "fact-00", FAKE_MODEL_ID).len(), 2);
    assert_eq!(fact_debt(&coord, &h), 0);
}
#[test]
fn span_duty_reports_fact_give_way() {
    let mut coord = EstateCoordinator::new();
    let h = EstateStores::new().open(&mut coord);
    let store = coord.vector_store_for(&h).unwrap();
    let encoder = ScriptedSpanEncoder::live();
    coord.run_span_encode_batch_with(&h, Some(&encoder), &store, 16, NOW).unwrap();
    assert_eq!(span_debt(&coord, &h), 0);
    for i in 1..=10 { file_named_fact(&coord, &h, &format!("fact-{i:02}")); }
    assert_eq!(span_debt(&coord, &h), 0);
    coord.install_span_encoder_for_testing(&h, Arc::new(encoder));
    coord.provision_encoder_batch(&h, 16).unwrap();
    assert!(coord.enqueue_duty(&h, DutyKind::SpanEncode, NOW).unwrap());
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let ticket = Rc::new(RefCell::new(None));
    let held = ticket.clone();
    let gate = coord.foreground_gate();
    EstateCoordinator::set_fact_write_chunk_probe(Some(Box::new(move || {
        counted.set(counted.get() + 1);
        if counted.get() == 2 { *held.borrow_mut() = Some(gate.enter()); }
    })));
    let report = coord.drain_duty(&h, DutyKind::SpanEncode, NOW).unwrap();
    EstateCoordinator::set_fact_write_chunk_probe(None);

    assert_eq!(calls.get(), 2);
    assert_eq!(report.jobs_run, 1);
    assert_eq!(report.units_paid, 8);
    assert_eq!(fact_debt(&coord, &h), 2);
    for i in 1..=10 {
        let id = format!("fact-{i:02}");
        assert_eq!(fact_rows(&store, &id, FAKE_MODEL_ID).len(), if i <= 8 { 2 } else { 0 });
    }
    drop(ticket.borrow_mut().take());
    let resumed = coord.drain_duty(&h, DutyKind::SpanEncode, NOW).unwrap();
    assert_eq!(resumed.jobs_run, 1);
    assert!(resumed.units_paid >= 2);
    assert_eq!(fact_debt(&coord, &h), 0);
}
