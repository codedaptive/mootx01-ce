// codechi:test rit
// stale_handle_registry_first_tests.rs — the duty census, the fact-extraction
// work status and the reindex sweep resolve the handle through the registry
// first, so a handle not in it (closed, never opened) answers EstateNotOpen
// (spec B-2; the census also takes no count or reading for it).
//
// Swift twin: Tests/GeniusLocusKitTests/StaleHandleRegistryFirstTests.swift
// (the sweep only); the Swift census on a stale handle is in
// DutyCensusCloseWindowTests.swift; no Swift test covers the fact-extraction
// work status on a stale handle.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{GeniusLocusKitError, VerbDispatchError};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// A provisioned estate: open, with a Corpus registered.
fn provision() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Stale Handle Registry First".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 0,
        zoom_window_high: 999,
        framework_profile: "Test".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(new_database, store, storage_dyn, None, OwnerCredentials::new("stale-registry-first"),
            params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");
    (coord, handle)
}

/// A coordinator and a handle the registry does not hold, in `state`:
/// `closed`, `never opened`, or `mid-close` (closed, then the saved Corpus
/// registered back, so a Corpus is present with no registry entry).
fn stale(state: &str) -> (EstateCoordinator, EstateHandle) {
    let (mut coord, handle) = provision();
    match state {
        "never opened" => (coord, EstateHandle::new([7; 16], 0, 100).unwrap()),
        _ => {
            let corpus = coord.corpus_for(&handle).expect("corpus registered");
            coord.close(&handle).expect("close");
            if state == "mid-close" {
                coord.register_corpus(&handle, corpus).expect("re-register corpus");
            }
            (coord, handle)
        }
    }
}

#[test]
fn duty_debt_refuses_stale_handle() {
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        for kind in DutyKind::ALL {
            let (coord, handle) = stale(state);
            let got = coord.duty_debt_at(&handle, kind, NOW);
            if !matches!(got, Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid) {
                failures.push(format!("{state} {kind:?}: got {got:?}"));
            }
            if coord.duty_census(&handle).is_some() {
                failures.push(format!("{state} {kind:?}: a census entry was made"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn fact_extraction_work_status_refuses_stale_handle() {
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        let (coord, handle) = stale(state);
        let got = coord.fact_extraction_work_status(&handle, NOW);
        if !matches!(got, Err(GeniusLocusKitError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid) {
            failures.push(format!("{state}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn sweep_reindex_missing_refuses_stale_handle() {
    let mut failures = Vec::new();
    for state in ["closed", "never opened", "mid-close"] {
        let (coord, handle) = stale(state);
        let got = coord.sweep_reindex_missing(&handle, None, NOW).map(|found| found.is_some());
        if !matches!(got, Err(VerbDispatchError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid) {
            failures.push(format!("{state}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
