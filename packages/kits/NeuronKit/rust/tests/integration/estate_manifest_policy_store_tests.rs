//! Manifest-backed daemon state: the manifest-backed policy stores persist dreaming/maintenance
//! policy and daemon cycle state through GLK `meta` / `set_meta`. These tests prove the
//! round-trip over a real in-memory estate opened through `EstateCoordinator`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use neuron_kit::dreaming_cycle::{DreamingDaemonState, DreamingPolicy, DreamingPolicyStore};
use neuron_kit::estate_manifest_policy_store::{
    EstateManifestDreamingPolicyStore, EstateManifestMaintenancePolicyStore,
};
use neuron_kit::maintenance_cycle::{
    MaintenanceDaemonState, MaintenancePolicy, MaintenancePolicyStore,
};
use neuron_kit::solver_bandit::{DreamingTriggerMode, SolverBandit};

const NOW: i64 = 1_700_000_000;

fn estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("policy-store-test"), 0, 100).unwrap();
    (Arc::new(Mutex::new(coord)), handle)
}

fn dreaming_state(cycle_count: i64) -> DreamingDaemonState {
    let mut consolidated = BTreeMap::new();
    consolidated.insert("a|b".to_string(), 0.88_f32);
    DreamingDaemonState {
        last_timer_fire_epoch_secs: Some(1_700_000_000.0),
        proposed_keys: vec!["a|b".to_string(), "c|d".to_string()],
        last_reindex_vocab: 1_234,
        consolidated,
        cycle_count,
        co_recall_counts: BTreeMap::new(),
        last_theta_run_epoch_secs: None,
        last_beta_run_epoch_secs: None,
        last_omega_run_epoch_secs: None,
        last_co_recalled_epoch_secs: BTreeMap::new(),
    }
}

/// Each dreaming value is absent before its first save and reads back as saved.
#[test]
fn dreaming_values_round_trip_through_manifest() {
    let (coord, handle) = estate();
    let mut dstore = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    assert_eq!(dstore.try_load_policy(), Ok(None), "policy absent before first save");
    assert_eq!(dstore.load_bandit(), None, "bandit absent before first save");
    assert_eq!(dstore.load_daemon_state(), None, "state absent before first save");

    let mut policy = DreamingPolicy::default();
    policy.min_confidence = 0.8;
    policy.tick_interval_ms = 45_000;
    dstore.save_policy(policy);
    assert_eq!(dstore.try_load_policy(), Ok(Some(policy)));

    let mut bandit = SolverBandit::default();
    bandit.observe(DreamingTriggerMode::Timer, 1.0);
    bandit.observe(DreamingTriggerMode::Event, 0.0);
    dstore.save_bandit(bandit.clone());
    assert_eq!(dstore.load_bandit(), Some(bandit));

    dstore.save_daemon_state(dreaming_state(7));
    assert_eq!(dstore.load_daemon_state(), Some(dreaming_state(7)));
}

/// Each maintenance value is absent before its first save and reads back as saved.
#[test]
fn maintenance_values_round_trip_through_manifest() {
    let (coord, handle) = estate();
    let mut mstore = EstateManifestMaintenancePolicyStore::new(Arc::clone(&coord), handle);
    assert_eq!(mstore.load_policy(), None);
    assert_eq!(mstore.load_daemon_state(), None);

    let policy = MaintenancePolicy::default();
    mstore.save_policy(policy);
    assert_eq!(mstore.load_policy(), Some(policy));

    let state = MaintenanceDaemonState {
        last_fire_epoch_secs: Some(1_700_000_500.0),
        last_audit_check_epoch_secs: Some(1_700_000_400.0),
        proposed_keys: vec!["decay:room-1".to_string(), "tombstone:row-9".to_string()],
        cycle_count: 3,
        last_performance_health_epoch_secs: None,
        performance_health_watermark_ms: 0,
    };
    mstore.save_daemon_state(state.clone());
    assert_eq!(mstore.load_daemon_state(), Some(state));
}

/// A present value that does not decode loads as `None` (the dreaming policy as `Ok(None)`), for every key.
#[test]
fn undecodable_values_load_as_none() {
    let (coord, handle) = estate();
    for key in [
        "neuronkit.dreaming.policy", "neuronkit.dreaming.bandit", "neuronkit.dreaming.state",
        "neuronkit.maintenance.policy", "neuronkit.maintenance.state",
    ] {
        coord.lock().unwrap().set_meta(&handle, key, "{not json").unwrap();
    }
    let dstore = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    let mstore = EstateManifestMaintenancePolicyStore::new(Arc::clone(&coord), handle);
    assert_eq!(dstore.try_load_policy(), Ok(None));
    assert_eq!(dstore.load_bandit(), None);
    assert_eq!(dstore.load_daemon_state(), None);
    assert_eq!(mstore.load_policy(), None);
    assert_eq!(mstore.load_daemon_state(), None);
}

/// Two stores over the same estate observe each other's writes — the persistence is in
/// the estate manifest, not store-local memory (the cross-restart property, simulated by
/// a second store instance).
#[test]
fn daemon_state_persists_across_store_instances() {
    let (coord, handle) = estate();
    let mut first = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    first.save_daemon_state(dreaming_state(1));

    let second = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    assert_eq!(second.load_daemon_state(), Some(dreaming_state(1)));
}

/// Policy loads distinguish absent or malformed values from coordinator and GLK failures.
#[test]
fn dreaming_try_load_policy_tells_failure_from_absence() {
    use genius_locus_kit::GeniusLocusKitError;
    use neuron_kit::dreaming_cycle::DreamingPolicyLoadError;

    let (coord, handle) = estate();
    let mut store = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    assert_eq!(store.try_load_policy(), Ok(None), "absent policy");

    let mut policy = DreamingPolicy::default();
    policy.min_confidence = 0.8;
    policy.tick_interval_ms = 45_000;
    store.save_policy(policy);
    assert_eq!(store.try_load_policy(), Ok(Some(policy)), "saved policy");

    coord.lock().unwrap().set_meta(&handle, "neuronkit.dreaming.policy", "{not json").unwrap();
    assert_eq!(store.try_load_policy(), Ok(None), "malformed policy");

    let (coord, handle) = estate();
    let store = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    coord.lock().unwrap().close(&handle).unwrap();
    assert!(
        matches!(store.try_load_policy(), Err(DreamingPolicyLoadError::Glk(
            GeniusLocusKitError::EstateNotOpen { .. }
        ))),
        "stale handle returns a GLK error"
    );

    let (coord, handle) = estate();
    let store = EstateManifestDreamingPolicyStore::new(Arc::clone(&coord), handle);
    let _ = std::thread::spawn(move || {
        let _guard = coord.lock().unwrap();
        panic!("poison coordinator for policy load");
    }).join();
    assert!(
        matches!(store.try_load_policy(), Err(DreamingPolicyLoadError::CoordinatorPoisoned)),
        "poisoned coordinator returns its error"
    );
}
