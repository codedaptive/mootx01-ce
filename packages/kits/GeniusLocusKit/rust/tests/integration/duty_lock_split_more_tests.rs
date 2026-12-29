use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc};

use genius_locus_kit::{brain::duty_queue::{set_duty_step_probe, DutyClaim, DutyKind, DutyLimits},
    lattice_suggestion_adapter::LatticeSuggestionAdapter,
    preferred_worker::{FeaturePreference, ProviderUpgradeMode, ProviderUpgradePolicy, QualifiedWorkerProfile, WorkerResourceClass, CoordinationPolicy},
    preferred_worker_control::{PreferredWorkerConfiguration, ProviderUpgradeStore}, EstateCoordinator, EstateHandle};
use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};
use persistence_kit::TypedValue;

use super::duty_lock_split_support::{lattice_catalog_policy, lattice_fixture, model_phase_rooms_fixture, run_model_phase_unlocked, Scorer, SecondCallMode};
use super::span_encoder_lane_support::NOW;

fn arrange_lattice_upgrades(coord: &mut EstateCoordinator, handle: &EstateHandle, ids: &[String])
    -> (ProviderUpgradeStore, Vec<genius_locus_kit::preferred_worker::ProviderUpgradeTicket>) {
    let (catalog, policy) = lattice_catalog_policy();
    let old = Scorer { calls: Arc::new(AtomicUsize::new(0)), mode: SecondCallMode::Ok, old: true };
    assert_eq!(coord.run_lattice_score_batch(handle, &old, &catalog, &policy, 32, NOW).unwrap().scored, 2);
    let estate = coord.estate_for(handle).unwrap();
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let work_keys = ids.iter().map(|id| {
        let drawer = estate.drawer_by_id(id).unwrap().unwrap();
        LatticeSuggestionAdapter::work_key(LatticeSuggestionAdapter::source_revision(&estate_id, &drawer), &policy)
    }).collect();
    let profiles = [("duty-phase-old", "old", 1), ("duty-phase-recipe", "test", 2)]
        .into_iter().map(|(recipe, profile, rank)| QualifiedWorkerProfile {
            task_id: "lattice-score".into(), language: "en".into(), shape_ids: ["fdc.filing".into()].into(),
            package_id: "duty-phase-classifier".into(), provider_recipe_id: recipe.into(),
            contract_version: 1, quality_profile_id: profile.into(), rank,
        }).collect();
    coord.configure_preferred_worker(handle, PreferredWorkerConfiguration { local_device_id: "local".into(),
        language: "en".into(), authorized_scope_ref: "scope".into(), catalog: profiles,
        resource_class: WorkerResourceClass::Desktop, policy: CoordinationPolicy::default() }).unwrap();
    let mut feature = FeaturePreference::enabled("lattice-score");
    feature.upgrade_policy = ProviderUpgradePolicy { mode: ProviderUpgradeMode::SelectedSources,
        work_keys, maximum_sources_per_batch: 2 };
    coord.set_feature_preference(handle, &feature, 0).unwrap();
    let tickets = coord.prepare_provider_upgrade_batch(handle, "lattice-score", 2, NOW).unwrap();
    assert_eq!(tickets.len(), 2);
    let checkpoints = coord.anomaly_sweep_prepare(handle, 0, NOW).unwrap().checkpoints;
    (ProviderUpgradeStore::new(checkpoints), tickets)
}

#[test]
fn chest_rebin_model_phase_runs_without_the_coordinator_lock() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("chest-phase"), 0, 100).unwrap();
    let frames = (0..engram_lib::chest_placement::CAPACITY).map(|i| CaptureFrame::new(
        &format!("Project Falcon status note {i}: deploy to the staging cluster."), CaptureChannel::Typed,
        "chest-phase", LatticeAnchor::udc("000"), "test", "test-v1")).collect();
    coord.capture_batch(&handle, frames, NOW).unwrap();
    let owed = coord.chest_rebin_owed_rooms(&handle).unwrap().unwrap();
    assert_eq!(owed.len(), 1);
    let (wing, room) = &owed[0];
    let before = coord.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    assert!(!before.iter().any(|container| container.wing == *wing && container.room == *room));
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::ChestRebin);
    let guard = host.lock().unwrap();
    let standing = guard.estate_for(&handle).unwrap().containers_in(wing, room).unwrap();
    let after = guard.anomaly_sweep_owed_containers(&handle, NOW).unwrap().unwrap();
    let standing_ids: BTreeSet<_> = standing.iter().map(|c| c.chest_node_id.to_lowercase()).collect();
    let owed_ids: BTreeSet<_> = after.iter().filter(|c| c.wing == *wing && c.room == *room)
        .map(|c| c.node_id.to_lowercase()).collect();
    assert!(available);
    assert!(recalled);
    assert_eq!(report.units_paid, 1);
    assert_eq!(guard.duty_debt_at(&handle, DutyKind::ChestRebin, NOW).unwrap(), 0);
    assert!(!standing.is_empty());
    assert!(standing.iter().all(|c| c.count < engram_lib::chest_placement::CAPACITY));
    assert_eq!(standing_ids, owed_ids);
}

#[test]
fn chest_rebin_run_error_leaves_the_earlier_room_owed() {
    let scratch = crate::scratch::ScratchDir::new("chest-rebin-failure");
    let (mut coord, handle, storage) = super::duty_stream_support::open(&scratch.file("estate.sqlite"));
    for room in ["rebin-alpha", "rebin-beta"] {
        let frames = (0..engram_lib::chest_placement::CAPACITY).map(|i| CaptureFrame::new(
            format!("Project Falcon status note {i}: staging deployment."), CaptureChannel::Typed,
            room, LatticeAnchor::udc("000"), "test", "test-v1")).collect();
        coord.capture_batch(&handle, frames, NOW).unwrap();
    }
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, NOW).unwrap(), 2);
    coord.configure_duty_limits(&handle, DutyLimits { chest_rebin_batch: 2, ..DutyLimits::default() });
    assert!(coord.enqueue_duty(&handle, DutyKind::ChestRebin, NOW).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::ChestRebin, NOW).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let owed = coord.duty_census(&handle).unwrap().owed_scopes[&DutyKind::ChestRebin].clone();
    assert_eq!(owed.len(), 2);
    let (wing, room) = owed[0].split_once('\u{1f}').unwrap();
    let (wing, room) = (wing.to_string(), room.to_string());
    let estate = coord.estate_for(&handle).unwrap().clone();
    let first_rebinned = Rc::new(Cell::new(false));
    let observed = Rc::clone(&first_rebinned);
    let calls = Cell::new(0);
    set_duty_step_probe(Some(Box::new(move || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            let standing = estate.containers_in(&wing, &room).unwrap();
            observed.set(!standing.is_empty() && standing.iter().all(|c| c.count < engram_lib::chest_placement::CAPACITY));
            super::duty_stream_support::drop_stored_table("drawers", storage.as_ref());
        }
    })));
    let output = work.run(&coord.foreground_gate());
    set_duty_step_probe(None);
    assert!(first_rebinned.get());
    assert!(coord.commit_duty(&handle, output, NOW).is_err());
    let census = coord.duty_census(&handle).unwrap();
    assert_eq!(census.owed_scopes[&DutyKind::ChestRebin], owed);
    assert_eq!(census.counts[&DutyKind::ChestRebin], 2);
}

#[test]
fn lattice_score_model_phase_runs_without_the_coordinator_lock() {
    let (coord, handle, store, ids, calls) = lattice_fixture(SecondCallMode::Ok);
    assert_eq!(coord.lattice_score_owed_count(&handle).unwrap(), 2);
    let (host, report, available, recalled) = run_model_phase_unlocked(coord, &handle, DutyKind::LatticeScore);
    let guard = host.lock().unwrap();
    let scores = guard.review_active_lattice_scores(&handle, &ids).unwrap();
    let rows = store.storage().unwrap().row_store().query("derivation_results", None, &[], None, None).unwrap();
    assert!(available);
    assert!(recalled);
    assert_eq!(report.units_paid, 2);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(guard.lattice_score_owed_count(&handle).unwrap(), 0);
    assert_eq!(scores.len(), 1);
    assert_eq!(scores[0].suggested_code, "600");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.iter().filter(|r| matches!(r.get("outcome"), Some(TypedValue::Text(value)) if value == "filtered_negative")).count(), 1);
}

#[test]
fn lattice_score_scorer_error_commits_nothing() {
    for (name, mode) in [("scorer throws", SecondCallMode::Fail), ("mismatched result", SecondCallMode::Mismatch)] {
        let (mut coord, handle, store, ids, calls) = lattice_fixture(mode);
        let (upgrades, tickets) = arrange_lattice_upgrades(&mut coord, &handle, &ids);
        let first_state = upgrades.ticket(&tickets[0].id).unwrap().unwrap().state;
        let before = coord.review_active_lattice_scores(&handle, &ids).unwrap();
        assert_eq!(before.len(), 2, "{name}");
        assert!(coord.enqueue_duty(&handle, DutyKind::LatticeScore, NOW).unwrap(), "{name}");
        let error = coord.drain_duty(&handle, DutyKind::LatticeScore, NOW).unwrap_err();
        let rows = store.storage().unwrap().row_store().query("derivation_results", None, &[], None, None).unwrap();
        match error {
            genius_locus_kit::coordinator::GeniusLocusKitError::UnderlyingEstateFailure { reason } =>
                assert!(reason.starts_with("duty lattice-score:"), "{name}: {reason}"),
            other => panic!("{name}: unexpected error: {other:?}"),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2, "{name}");
        assert_eq!(rows.len(), 2, "{name}");
        let after = coord.review_active_lattice_scores(&handle, &ids).unwrap();
        assert_eq!(after.iter().map(|s| &s.result_id).collect::<BTreeSet<_>>(),
            before.iter().map(|s| &s.result_id).collect::<BTreeSet<_>>(), "{name}");
        assert_eq!(upgrades.ticket(&tickets[1].id).unwrap().unwrap().state,
            genius_locus_kit::preferred_worker::ProviderUpgradeState::Rejected, "{name}");
        assert_eq!(upgrades.ticket(&tickets[0].id).unwrap().unwrap().state, first_state, "{name}");
    }
}

#[test]
fn room_topics_run_error_leaves_the_earlier_room_owed() {
    let (mut coord, handle, _) = model_phase_rooms_fixture(&[
        ("model-room", ["Sanjay loves painting in Brazil and runs marathons in Rio.",
            "Priya reviewed the Geneva contract with Sarah.", "Maria manages the Falcon deployment in London."]),
        ("model-room-two", ["Tomas visited Berlin with Anna last spring.", "Kenji leads the Orion project in Tokyo.",
            "Lena audits the Atlas budget in Paris."]),
    ]);
    let estate = coord.estate_for(&handle).unwrap();
    estate.rebin_room("Engineering", "model-room", NOW).unwrap();
    estate.rebin_room("Engineering", "model-room-two", NOW).unwrap();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::RoomTopics, NOW).unwrap(), 2);
    assert!(coord.enqueue_duty(&handle, DutyKind::RoomTopics, NOW).unwrap());
    let work = match coord.claim_duty(&handle, DutyKind::RoomTopics, NOW).unwrap() {
        DutyClaim::Work(work) => work,
        DutyClaim::Settled(_) => panic!("expected claimed work"),
    };
    let owed = coord.duty_census(&handle).unwrap().owed_scopes[&DutyKind::RoomTopics].clone();
    coord.rebuild_room_topics(&handle, &owed[0], NOW, &Default::default(), &AtomicBool::new(false)).unwrap();
    coord.estate_for(&handle).unwrap().node_store().unwrap()
        .tombstone_node(uuid::Uuid::parse_str(&owed[1]).unwrap(), NOW).unwrap();

    let failed = coord.commit_duty(&handle, work.run(&coord.foreground_gate()), NOW).is_err();
    let census = coord.duty_census(&handle).unwrap();

    for (name, holds) in [
        ("the run error fails the drain", failed),
        ("both rooms stay owed", census.owed_scopes[&DutyKind::RoomTopics] == owed),
        ("the count still holds both rooms", census.counts[&DutyKind::RoomTopics] == 2),
    ] { assert!(holds, "{name}"); }
}
