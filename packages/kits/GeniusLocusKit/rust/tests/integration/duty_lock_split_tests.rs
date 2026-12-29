use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::blocking_span_encoder::BlockingSpanEncoder;
use crate::duty_lock_split_support::{model_phase_fixture, run_model_phase_unlocked};
use crate::span_encoder_lane_support::{capture_drawer, EstateStores, NOW};

#[test]
fn fact_extraction_without_extractor_pays_zero() {
    let (mut coord, handle, _) = super::fact_extraction_off_support::estate();
    super::fact_extraction_off_support::capture(&mut coord, &handle);
    let _ = coord.enqueue_duty(&handle, DutyKind::FactExtraction, NOW).unwrap();
    let report = match coord.claim_duty(&handle, DutyKind::FactExtraction, NOW).unwrap() {
        DutyClaim::Settled(report) => report,
        DutyClaim::Work(work) => {
            let output = work.run(&coord.foreground_gate());
            coord.commit_duty(&handle, output, NOW).unwrap()
        }
    };
    assert_eq!(report.units_paid, 0);
}

#[test]
fn span_encode_model_call_runs_without_the_coordinator_lock() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let encoder = BlockingSpanEncoder::new(Arc::new(AtomicUsize::new(0)), Some((entered_tx, release_rx)));
    coord.install_span_encoder_for_testing(&handle, Arc::new(encoder));
    capture_drawer(&coord, &handle);
    assert!(coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap());

    let gate = coord.foreground_gate();
    let host = Arc::new(Mutex::new(coord));
    let worker_host = Arc::clone(&host);
    let worker_handle = handle.clone();
    let worker = thread::spawn(move || {
        let claim = worker_host.lock().unwrap()
            .claim_duty(&worker_handle, DutyKind::SpanEncode, NOW).unwrap();
        let work = match claim {
            DutyClaim::Work(work) => work,
            DutyClaim::Settled(_) => panic!("expected claimed work"),
        };
        let output = work.run(&gate);
        worker_host.lock().unwrap().commit_duty(&worker_handle, output, NOW).unwrap()
    });

    entered_rx.recv().expect("model call entered");
    let (lock_available, recall_succeeded) = match host.try_lock() {
        Ok(guard) => (true, guard.recall_kg_facts(&handle).is_ok()),
        Err(_) => (false, false),
    };
    release_tx.send(()).expect("release model call");
    let report = worker.join().expect("duty worker");
    let rows = [
        ("host coordinator lock is available", lock_available),
        ("foreground fact recall succeeds", recall_succeeded),
        ("the claimed job is paid", report.jobs_run == 1 && report.units_paid > 0),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    host.lock().unwrap().close(&handle).unwrap();
}

#[test]
fn busy_gate_before_run_makes_no_model_call() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let calls = Arc::new(AtomicUsize::new(0));
    coord.install_span_encoder_for_testing(&handle, Arc::new(BlockingSpanEncoder::new(Arc::clone(&calls), None)));
    capture_drawer(&coord, &handle);
    assert!(coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap());

    let work = match coord.claim_duty(&handle, DutyKind::SpanEncode, NOW).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let gate = coord.foreground_gate();
    let ticket = gate.enter();
    let output = work.run(&gate);
    let calls_while_busy = calls.load(Ordering::SeqCst);
    let yielded = coord.commit_duty(&handle, output, NOW).unwrap();
    drop(ticket);
    let paid = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();

    let rows = [
        ("no span model call while busy", calls_while_busy == 0),
        ("the yielded work paid nothing", yielded.units_paid == 0 && !yielded.made_progress),
        ("the later drain pays the debt", paid.units_paid > 0),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    coord.close(&handle).unwrap();
}

#[test]
fn facts_backfill_model_phase_runs_without_the_coordinator_lock() {
    let (coord, handle, drawers) = model_phase_fixture();
    for (id, _) in &drawers {
        coord.estate_for(&handle).unwrap().set_ssc_facts_at(id, None, NOW).unwrap();
    }
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::FactsBackfill);
    let guard = host.lock().unwrap();
    let facts_restored = drawers.iter().all(|(id, facts)| guard.estate_for(&handle).unwrap()
        .drawer_by_id(id).unwrap().unwrap().ssc_facts.as_ref() == Some(facts));
    for (name, holds) in [
        ("coordinator available", available),
        ("foreground recall succeeds", recalled),
        ("three anchoring drawers paid", report.units_paid == 3),
        ("original facts restored", facts_restored),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn facts_backfill_busy_gate_before_run_writes_nothing() {
    let (mut coord, handle, drawers) = model_phase_fixture();
    for (id, _) in &drawers {
        coord.estate_for(&handle).unwrap().set_ssc_facts_at(id, None, NOW).unwrap();
    }
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let gate = coord.foreground_gate();
    let ticket = gate.enter();
    let output = work.run(&gate);
    let report = coord.commit_duty(&handle, output, NOW).unwrap();
    let none_written = drawers.iter().all(|(id, _)| coord.estate_for(&handle).unwrap()
        .drawer_by_id(id).unwrap().unwrap().ssc_facts.is_none());
    drop(ticket);
    assert!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap());
    let later = coord.drain_duty(&handle, DutyKind::FactsBackfill, NOW).unwrap();
    let restored = drawers.iter().all(|(id, facts)| coord.estate_for(&handle).unwrap()
        .drawer_by_id(id).unwrap().unwrap().ssc_facts.as_ref() == Some(facts));
    for (name, holds) in [
        ("busy run writes no facts", none_written),
        ("busy run pays nothing", report.units_paid == 0),
        ("later drain pays three", later.units_paid == 3),
        ("later drain restores facts", restored),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn room_topics_model_phase_runs_without_the_coordinator_lock() {
    let (coord, handle, drawers) = model_phase_fixture();
    let room = coord.estate_for(&handle).unwrap().drawer_by_id(&drawers[0].0).unwrap().unwrap().parent_node_id;
    coord.estate_for(&handle).unwrap().rebin_room("Engineering", "model-room", NOW).unwrap();
    let before = coord.query_room_topics(&handle, &room, "painting", &Filter::Unconfirmed, 10, 10, None).unwrap();
    assert_ne!(before.read_receipt.availability, "available");
    assert!(before.read_receipt.generation.is_none());
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RoomTopics, NOW).unwrap(), 1);
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::RoomTopics);
    let guard = host.lock().unwrap();
    let debt = guard.duty_debt_at(&handle, DutyKind::RoomTopics, NOW).unwrap();
    let topics = guard.query_room_topics(&handle, &room, "painting", &Filter::Unconfirmed, 10, 10, None).unwrap();
    assert_eq!(topics.read_receipt.availability, "available");
    assert!(topics.read_receipt.generation.is_some());
    assert!(topics.items.iter().any(|item| item.topic.as_ref().is_some_and(|topic| !topic.labels.is_empty())));
    for (name, holds) in [
        ("coordinator available", available),
        ("foreground recall succeeds", recalled),
        ("one room paid", report.units_paid == 1),
        ("room debt cleared", debt == 0),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn wing_lexicon_model_phase_runs_without_the_coordinator_lock() {
    let (coord, handle, _) = model_phase_fixture();
    let storage = coord.inventory_snapshot_storage(&handle).unwrap();
    let rows = storage.row_store().query("nodes", Some(&StoragePredicate::Eq(
        Column::new("nodes", "display_name"), TypedValue::Text("Engineering".into()))), &[], None, None).unwrap();
    let wing = match rows[0].get("id").unwrap() {
        TypedValue::Uuid(id) => id.to_string().to_lowercase(),
        TypedValue::Text(id) => id.to_lowercase(),
        other => panic!("unexpected wing id: {other:?}"),
    };
    let before = coord.query_wing_lexicon(&handle, &wing, "painting", 32).unwrap();
    assert_ne!(before.read_receipt.availability, "available");
    assert!(before.read_receipt.generation.is_none());
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::WingLexicon, NOW).unwrap(), 1);
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::WingLexicon);
    let guard = host.lock().unwrap();
    let debt = guard.duty_debt_at(&handle, DutyKind::WingLexicon, NOW).unwrap();
    let lexicon = guard.query_wing_lexicon(&handle, &wing, "painting", 32).unwrap();
    assert_eq!(lexicon.read_receipt.availability, "available");
    assert!(lexicon.read_receipt.generation.is_some());
    for (name, holds) in [
        ("coordinator available", available),
        ("foreground recall succeeds", recalled),
        ("one wing paid", report.units_paid == 1),
        ("wing debt cleared", debt == 0),
    ] { assert!(holds, "{name}"); }
}

#[test]
fn anomaly_sweep_model_phase_runs_without_the_coordinator_lock() {
    let (coord, handle, _) = model_phase_fixture();
    let owed = coord.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    assert_eq!(owed.len(), 1);
    let checkpoints = coord.centroid_checkpoint_store_for_tests(&handle).unwrap();
    let stream = queuekit::StreamId("anomaly-sweep-checkpoints".into());
    for container in &owed {
        let before = checkpoints.read(&queuekit::JobId(container.node_id.to_lowercase()), &stream).unwrap();
        assert!(before.map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()["dirty"] == true).unwrap_or(true));
    }
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::AnomalySweep);
    for container in &owed {
        let bytes = checkpoints.read(&queuekit::JobId(container.node_id.to_lowercase()), &stream).unwrap().unwrap();
        let row: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(row["container"], container.node_id.to_lowercase());
        assert_eq!(row["dirty"], false);
    }
    let remaining = host.lock().unwrap().anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    for (name, holds) in [
        ("coordinator available", available),
        ("foreground recall succeeds", recalled),
        ("one container scored", report.units_paid == 1),
        ("owed set cleared", remaining.is_empty()),
    ] { assert!(holds, "{name}"); }
}
