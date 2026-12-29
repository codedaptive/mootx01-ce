//! EstateManifestMaintenancePolicyStore over a real estate: it reads and writes the coordinator's meta and keeps the last value once the estate is quiesced.
use std::sync::{Arc, Mutex};

use neuron_kit::estate_manifest_policy_store::EstateManifestMaintenancePolicyStore;
use neuron_kit::maintenance_cycle::MaintenancePolicyStore;

use super::dream_state_estate::DreamStateEstate;

#[test]
fn maintenance_manifest_store_respects_coordinator_writes() {
    let estate = DreamStateEstate::open();
    let key = "neuronkit.maintenance.state";
    estate.coordinator.set_meta(&estate.handle, key, r#"{"last_fire_epoch_secs":null,"last_audit_check_epoch_secs":null,"proposed_keys":[],"cycle_count":7}"#).unwrap();
    let coord = Arc::new(Mutex::new(estate.coordinator));
    let mut policy = EstateManifestMaintenancePolicyStore::new(Arc::clone(&coord), estate.handle);
    let mut state = policy.load_daemon_state().unwrap();
    assert_eq!(state.cycle_count, 7);
    state.cycle_count = 8;
    policy.save_daemon_state(state.clone());
    let saved = coord.lock().unwrap().meta(&estate.handle, key).unwrap().unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&saved).unwrap()["cycle_count"], 8);

    coord.lock().unwrap().quiesce(&estate.handle).unwrap();
    state.cycle_count = 9;
    policy.save_daemon_state(state);
    assert_eq!(coord.lock().unwrap().meta(&estate.handle, key).unwrap().unwrap(), saved);

    let guard = coord.lock().unwrap();
    let borrowed = EstateManifestMaintenancePolicyStore::new(&*guard, estate.handle);
    assert_eq!(borrowed.load_daemon_state().unwrap().cycle_count, 8);
}
