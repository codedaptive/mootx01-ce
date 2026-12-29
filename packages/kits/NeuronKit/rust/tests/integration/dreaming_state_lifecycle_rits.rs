//! RIT: NeuronKit governor/THETA and manifest adapters join real GLK/LocusKit.
//! Twin: DreamingStateLifecycleRITTests.swift. No sleeps or model assets.
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::tunnel_operational::TunnelLifecycle;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::dreaming_cycle::{DreamingDaemon, DreamingPolicy};
use neuron_kit::{EstateDreamingReader, EstateDreamingSink};
use super::dream_state_estate::{DreamStateEstate, NOW_MILLIS, NOW_SECONDS};
use super::dream_state_manifest_store::DreamStateManifestStore;

#[test]
fn rit_unchanged_governor_tick_makes_no_dreaming_state_write() {
    let inner: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let observed = Arc::new(DreamStateManifestStore::new(inner));
    let store: Arc<dyn DrawerStore> = observed.clone();
    // The estate is opened over the observer: the governor's policy saves go through
    // GLK into the estate's own store, so only this wiring lets the counter see them.
    let estate = DreamStateEstate::open_over(Arc::clone(&store));
    let handle = estate.handle;
    let coordinator = Arc::new(Mutex::new(estate.coordinator));
    let empty_pool = std::env::temp_dir().join(format!("dream-state-rit-{}", uuid::Uuid::new_v4()));
    let mut governor = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coordinator), handle, 600_000, None,
        600_000, empty_pool.join("pool"), empty_pool.join("table"),
    ).with_session_id_source(Arc::new(|| "dream-state-rit".into()));
    let now = UNIX_EPOCH + Duration::from_secs(NOW_SECONDS as u64);
    governor.tick(now);
    let before = store.get_meta("neuronkit.dreaming.state").expect("state read").expect("stored state");
    let count = observed.writes.load(Ordering::SeqCst);
    assert!(count > 0, "positive control must observe real state writes");
    let state: neuron_kit::dreaming_cycle::DreamingDaemonState = serde_json::from_str(&before).expect("decode state");
    assert_eq!(state.last_theta_run_epoch_secs, Some(NOW_SECONDS as f64));
    assert_eq!(state.last_beta_run_epoch_secs, Some(NOW_SECONDS as f64));
    assert_eq!(state.last_omega_run_epoch_secs, Some(NOW_SECONDS as f64));
    let report = governor.tick(now);
    assert!(!report.dreaming_fired);
    assert_eq!(store.get_meta("neuronkit.dreaming.state").expect("state read"), Some(before));
    assert_eq!(observed.writes.load(Ordering::SeqCst), count);
    governor.stop();
    coordinator.lock().expect("coordinator").close(&handle).expect("close estate");
}

#[test]
fn rit_accepted_tunnel_settles_key_then_retirement_allows_reproposal() {
    let mut estate = DreamStateEstate::open();
    let ids = estate.seed_used_pair();
    let mut canonical = ids.clone();
    canonical.sort();
    let key = canonical.join("|");
    let mut daemon = DreamingDaemon::new(DreamingPolicy {
        min_success_rate: 0.1, min_confidence: 0.1, min_attempts: 1, ..Default::default()
    });
    let mut theta = |now: i64| {
        let reader = EstateDreamingReader::new(&estate.coordinator, &estate.handle,
            "2023-11-13T22:13:20.000Z", "2023-11-14T22:13:22.000Z", now as f64).expect("real reader");
        let mut sink = EstateDreamingSink::new(&estate.coordinator, estate.handle, now * 1000);
        let report = daemon.run_theta_cycle(now as f64, &reader, &mut sink).expect("THETA has real used traces");
        assert!(sink.write_errors.is_empty(), "{:?}", sink.write_errors);
        (report, daemon.daemon_state())
    };
    let (initial, state) = theta(NOW_SECONDS);
    assert_eq!(initial.proposals_emitted.len(), 1);
    assert_eq!(state.proposed_keys, vec![key.clone()]);
    assert_eq!(estate.store.all_proposals().expect("proposals").len(), 1);
    let mut frame = TunnelCaptureFrame::new("w", "dream-state", "w", "dream-state", "related", "integration");
    frame.source_drawer_id = Some(ids[0].clone());
    frame.target_drawer_id = Some(ids[1].clone());
    frame.lifecycle = TunnelLifecycle::Proposed;
    let tunnel = estate.coordinator.capture_tunnel(&estate.handle, frame, NOW_MILLIS).expect("proposed tunnel");
    assert_eq!(tunnel.lifecycle(), TunnelLifecycle::Proposed);
    estate.coordinator.settle_tunnel(&estate.handle, &tunnel.id, true, "user", None, NOW_SECONDS + 1).expect("accept");
    let active = estate.coordinator.all_active_tunnels(&estate.handle).expect("active rows");
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, tunnel.id);
    assert_eq!(active[0].lifecycle(), TunnelLifecycle::Active);
    let (settled, state) = theta(NOW_SECONDS + 1);
    assert!(settled.proposals_emitted.is_empty());
    assert_eq!(settled.suppressed_duplicates, 1);
    assert!(state.proposed_keys.is_empty());
    assert_eq!(estate.store.all_proposals().expect("proposals").len(), 1);
    estate.coordinator.retire_tunnel(&estate.handle, &tunnel.id, "user", NOW_SECONDS + 2).expect("retire");
    let retired = estate.coordinator.all_tunnels(&estate.handle).expect("tunnel rows");
    assert_eq!(retired.len(), 1);
    assert_eq!(retired[0].id, tunnel.id);
    assert!(retired[0].is_retired());
    assert!(estate.coordinator.all_active_tunnels(&estate.handle).expect("active rows").is_empty());
    let (reproposed, state) = theta(NOW_SECONDS + 2);
    assert_eq!(reproposed.proposals_emitted.len(), 1);
    assert_eq!(reproposed.suppressed_duplicates, 0);
    assert_eq!(reproposed.proposals_emitted[0].target, canonical[0]);
    assert_eq!(state.proposed_keys, vec![key]);
    let proposals = estate.store.all_proposals().expect("persisted proposals");
    assert_eq!(proposals.len(), 2);
    assert_ne!(proposals[0].id, proposals[1].id);
    assert!(proposals.iter().all(|proposal| proposal.target_row_id == canonical[0]));
    estate.close();
}
