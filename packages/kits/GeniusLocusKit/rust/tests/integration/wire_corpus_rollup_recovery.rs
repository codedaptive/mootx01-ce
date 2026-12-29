use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::{set_root_rebuild_step_probe, DutyClaim, DutyKind};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{EstateCoordinator, EstateHandle, WriteMode};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;
use persistence_kit::{Storage, TypedValue};

const T0: i64 = 1_600_000_000_000;
const T1: i64 = 1_700_000_000_000;
const T2: i64 = 1_710_000_000_000;
const T3: i64 = 1_720_000_000_000;

fn pending_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(T0, None).unwrap());
    let storage = store.storage().unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("rollup-recovery"), 0, i64::MAX).unwrap();
    let estate = coord.estate_for(&handle).unwrap();
    for (wing, room) in [("Science", "Lab"), ("Arts", "Studio")] {
        let mut frame = CaptureFrame::new(
            "seed drawer", CaptureChannel::Typed, room, LatticeAnchor::udc("001"),
            "rollup-recovery", "test-model",
        );
        frame.wing = Some(wing.to_owned());
        estate.capture(frame, T0).unwrap();
    }
    estate.set_meta("merkle_rollup_pending", "1").unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, T0).unwrap();
    (coord, handle, store, storage)
}

#[test]
fn serve_open_returns_before_the_rebuild_and_the_duty_clears_it() {
    let (mut coord, handle, _store, storage) = pending_estate();
    assert_eq!(DutyKind::RootRebuild.wire_name(), "root-rebuild");
    assert!(DutyKind::RESIDENT.contains(&DutyKind::RootRebuild));
    assert!(DutyKind::ALL.contains(&DutyKind::RootRebuild));
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
    let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
    assert!(!nodes.is_empty());
    assert!(nodes.iter().all(|node| node.values.get("updated_at") != Some(&TypedValue::Timestamp(T1))));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1);
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap());
    coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
    let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
    for depth in [0, 1, 2] {
        assert!(nodes.iter().any(|node| node.values.get("depth") == Some(&TypedValue::Int(depth))));
    }
    assert!(nodes.iter().all(|node| node.values.get("updated_at") == Some(&TypedValue::Timestamp(T2))));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 0);
}

#[test]
fn root_rebuild_debt_follows_the_meta_with_no_owed_flag() {
    for row in ["late-meta", "frozen", "mid-burst"] {
        let (mut coord, initial, store, storage) = pending_estate();
        if row != "mid-burst" {
            coord.estate_for(&initial).unwrap().set_meta("merkle_rollup_pending", "0").unwrap();
        }
        coord.wire_glk_substores(&initial, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
        let handle = match row {
            "frozen" => {
                coord.estate_for(&initial).unwrap().set_meta("merkle_rollup_pending", "1").unwrap();
                coord.close(&initial).unwrap();
                let frozen = coord.open_with_policy(store, OwnerCredentials::new("rollup-recovery"), 0, i64::MAX, false, true).unwrap();
                coord.wire_glk_substores_readonly(&frozen, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
                frozen
            }
            "late-meta" => {
                coord.estate_for(&initial).unwrap().set_meta("merkle_rollup_pending", "1").unwrap();
                initial
            }
            _ => {
                assert!(coord.hold_room_rollup_burst(&initial), "{row}: burst held");
                initial
            }
        };
        let meta = |coord: &EstateCoordinator| coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap();
        let nodes_at = |at: i64| {
            let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
            !nodes.is_empty() && nodes.iter().all(|node| node.values.get("updated_at") == Some(&TypedValue::Timestamp(at)))
        };
        assert_eq!(meta(&coord).as_deref(), Some("1"), "{row}: meta before drain");
        if row == "frozen" {
            assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 0, "{row}: initial debt");
            assert!(!coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap(), "{row}: enqueue");
            assert_eq!(coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap().units_paid, 0, "{row}: units paid");
            assert_eq!(meta(&coord).as_deref(), Some("1"), "{row}: meta after drain");
            continue;
        }
        assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1, "{row}: initial debt");
        assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap(), "{row}: enqueue");
        let report = coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
        assert!(nodes_at(T2), "{row}: rebuild updated nodes");
        if row == "mid-burst" {
            assert_eq!(report.units_paid, 0, "{row}: units paid");
            assert_eq!(meta(&coord).as_deref(), Some("1"), "{row}: meta after drain");
            assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 1, "{row}: debt after drain");
            let calm = coord.duty_census(&handle).unwrap().calm.get(&DutyKind::RootRebuild).cloned();
            assert_eq!(calm.and_then(|calm| calm.next_attempt_at_millis), Some(T2 + 60_000), "{row}: burst-pending pass backs off");
            assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T3).unwrap(), "{row}: enqueue retry");
            assert_eq!(coord.drain_duty(&handle, DutyKind::RootRebuild, T3).unwrap().units_paid, 0, "{row}: retry units paid");
            assert_eq!(meta(&coord).as_deref(), Some("1"), "{row}: meta after retry");
            assert!(nodes_at(T3), "{row}: retry updated nodes");
        } else {
            assert_eq!(report.units_paid, 1, "{row}: units paid");
            assert_eq!(meta(&coord).as_deref(), Some("0"), "{row}: meta after drain");
            assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 0, "{row}: debt after drain");
        }
    }
}

#[test]
fn a_failed_rebuild_leaves_the_flag_and_the_next_open_restarts_it() {
    let (mut coord, handle, store, storage) = pending_estate();
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    let root = StoragePredicate::Eq(Column::new("nodes", "depth"), TypedValue::Int(0));
    let rows = storage.row_store().query("nodes", Some(&root), &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    let created_hlc = rows[0].get("created_hlc").unwrap().clone();
    assert_eq!(storage.row_store().update("nodes", BTreeMap::from([("created_hlc".into(), TypedValue::Text("invalid".into()))]), &root).unwrap(), 1);
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap());
    let result = coord.drain_duty(&handle, DutyKind::RootRebuild, T1);
    assert!(result.is_err() || result.unwrap().units_paid == 0);
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1);
    assert_eq!(storage.row_store().update("nodes", BTreeMap::from([("created_hlc".into(), created_hlc)]), &root).unwrap(), 1);
    coord.close(&handle).unwrap();
    let reopened = coord.open(store, OwnerCredentials::new("rollup-recovery"), 0, i64::MAX).unwrap();
    coord.wire_glk_substores(&reopened, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    assert_eq!(coord.duty_debt_at(&reopened, DutyKind::RootRebuild, T1).unwrap(), 1);
    assert!(coord.enqueue_duty(&reopened, DutyKind::RootRebuild, T1).unwrap());
    coord.drain_duty(&reopened, DutyKind::RootRebuild, T2).unwrap();
    assert_eq!(coord.estate_for(&reopened).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
    let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
    assert!(!nodes.is_empty());
    assert!(nodes.iter().all(|node| node.values.get("updated_at") == Some(&TypedValue::Timestamp(T2))));
}

#[test]
fn a_busy_gate_between_claim_and_run_leaves_the_rebuild_owed() {
    let (mut coord, handle, _store, storage) = pending_estate();
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::RootRebuild, T1).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let gate = coord.foreground_gate();
    let ticket = gate.enter();
    let output = work.run(&gate);
    drop(ticket);
    let yielded = coord.commit_duty(&handle, output, T1).unwrap();
    assert_eq!(yielded.units_paid, 0);
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1);
    let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
    assert!(!nodes.is_empty());
    assert!(nodes.iter().all(|node| node.values.get("updated_at") != Some(&TypedValue::Timestamp(T2))));
    coord.enqueue_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
    coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 0);
    let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
    assert!(nodes.iter().all(|node| node.values.get("updated_at") == Some(&TypedValue::Timestamp(T2))));
}

#[test]
fn a_held_gate_between_containers_stops_the_rebuild_and_gives_way() {
    let (mut coord, handle, _store, storage) = pending_estate();
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::RootRebuild, T1).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let gate = coord.foreground_gate();
    let calls = Rc::new(Cell::new(0));
    let ticket = Rc::new(RefCell::new(None));
    let probe_calls = Rc::clone(&calls);
    let probe_ticket = Rc::clone(&ticket);
    let probe_gate = gate.clone();
    set_root_rebuild_step_probe(Some(Box::new(move || {
        probe_calls.set(probe_calls.get() + 1);
        if probe_calls.get() == 2 {
            *probe_ticket.borrow_mut() = Some(probe_gate.enter());
        }
    })));
    let output = work.run(&gate);
    set_root_rebuild_step_probe(None);
    assert_eq!(calls.get(), 2);
    drop(ticket.borrow_mut().take());
    let yielded = coord.commit_duty(&handle, output, T1).unwrap();
    assert_eq!(yielded.units_paid, 0);
    assert!(coord.duty_census(&handle).unwrap().calm.get(&DutyKind::RootRebuild).is_none());
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1);
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T2).unwrap());
    coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 0);
}

#[test]
fn a_rollup_landing_during_the_pass_keeps_the_rebuild_owed() {
    let (mut coord, handle, _store, storage) = pending_estate();
    coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T1).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::RootRebuild, T1).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let output = work.run(&coord.foreground_gate());
    let mut frame = CaptureFrame::new(
        "landing drawer", CaptureChannel::Typed, "Lab", LatticeAnchor::udc("001"),
        "rollup-recovery", "test-model",
    );
    frame.wing = Some("Science".to_owned());
    coord.capture_with_mode(&handle, frame, T1, WriteMode::Regular).unwrap();
    coord.await_encode_drain(&handle).unwrap();
    let landed = coord.commit_duty(&handle, output, T1).unwrap();
    assert_eq!(landed.units_paid, 0);
    assert!(coord.duty_census(&handle).unwrap().calm.get(&DutyKind::RootRebuild).is_none());
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T1).unwrap(), 1);
    assert!(coord.enqueue_duty(&handle, DutyKind::RootRebuild, T2).unwrap());
    coord.drain_duty(&handle, DutyKind::RootRebuild, T2).unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RootRebuild, T2).unwrap(), 0);
}

#[test]
fn a_burst_end_leaves_the_flag_while_a_rebuild_is_owed() {
    for (owed, expected) in [(true, "1"), (false, "0")] {
        let (mut coord, handle, _store, storage) = pending_estate();
        coord.wire_glk_substores(&handle, Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic], T1).unwrap();
        let corpus = coord.corpus_for(&handle).unwrap();
        assert_eq!(corpus.ingest_queue_depth().unwrap().0, 0);
        let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
        let room = nodes.iter().find(|node| node.get("depth") == Some(&TypedValue::Int(2))).unwrap();
        let room_id = match room.get("id").unwrap() {
            TypedValue::Uuid(id) => *id,
            TypedValue::Text(id) => uuid::Uuid::parse_str(id).unwrap(),
            value => panic!("unexpected room id: {value:?}"),
        };
        let pending = Mutex::new(Some(HashMap::from([(room_id, T2)])));
        let estate = coord.estate_for(&handle).unwrap();
        genius_locus_kit::run_encode_rider_seam(estate, Some(&corpus), &pending, owed, None, None, &[], "burst-end", T2);
        assert!(pending.lock().unwrap().is_none(), "owed={owed}");
        assert_eq!(estate.meta("merkle_rollup_pending").unwrap().as_deref(), Some(expected), "owed={owed}");
        let nodes = storage.row_store().query("nodes", None, &[], None, None).unwrap();
        assert!(nodes.iter().any(|node| node.get("id") == room.get("id")
            && node.get("updated_at") == Some(&TypedValue::Timestamp(T2))), "owed={owed}");
    }
}
