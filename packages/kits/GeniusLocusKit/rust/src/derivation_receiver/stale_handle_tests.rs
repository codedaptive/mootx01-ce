// codechi:test rit
//! The receiver's refusals, in their order: a quiesced or draining estate is
//! `EstateQuiesced`; then reconcile checks its limit (1..=256), even on a
//! stale handle; then a stale estate handle is the error `estate not open`.

use crate::{EstateCoordinator, EstateHandle, GeniusLocusKitError};
use crate::derivations::{DerivationDisposition, DerivationStore};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use std::sync::Arc;
use super::DerivationReceiverPolicies;

#[test]
fn a_stale_handle_is_refused_with_estate_not_open() {
    const NOW: i64 = 1_800_000_000_000;
    let policies = DerivationReceiverPolicies::default();
    let mut kit = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    store.storage().unwrap().open(&DerivationStore::schema_declaration()).unwrap();
    let closed = kit.open(store, OwnerCredentials::new("stale-handle"), 0, 100).unwrap();
    // While open, the handle reaches the result read: a missing result waits.
    assert_eq!(kit.accept_transferred_derivation(&closed, "absent", &policies, NOW), Ok(DerivationDisposition::Waiting));
    kit.close(&closed).unwrap();
    let never_opened = EstateHandle::new([7; 16], 0, 100).unwrap();
    let rows: [(&str, Result<(), String>); 4] = [
        ("accept, closed", kit.accept_transferred_derivation(&closed, "absent", &policies, NOW).map(|_| ())),
        ("reconcile, closed", kit.reconcile_derived_artifacts(&closed, 1, NOW, &policies).map(|_| ())),
        ("rewind, closed", kit.rewind_derivation_acceptance(&closed).map(|_| ())),
        ("accept, never opened", kit.accept_transferred_derivation(&never_opened, "absent", &policies, NOW).map(|_| ())),
    ];
    let failures: Vec<String> = rows.into_iter()
        .filter(|(_, got)| *got != Err("estate not open".to_string()))
        .map(|(name, got)| format!("{name}: {got:?}"))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn reconcile_checks_the_limit_before_the_handle() {
    const NOW: i64 = 1_800_000_000_000;
    let policies = DerivationReceiverPolicies::default();
    let mut kit = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    store.storage().unwrap().open(&DerivationStore::schema_declaration()).unwrap();
    let handle = kit.open(store, OwnerCredentials::new("limit-first"), 0, 100).unwrap();
    let mut rows: Vec<(&str, Result<(), String>)> = vec![
        ("limit 0, open", kit.reconcile_derived_artifacts(&handle, 0, NOW, &policies).map(|_| ())),
        ("limit 257, open", kit.reconcile_derived_artifacts(&handle, 257, NOW, &policies).map(|_| ())),
    ];
    kit.close(&handle).unwrap();
    rows.push(("limit 0, closed", kit.reconcile_derived_artifacts(&handle, 0, NOW, &policies).map(|_| ())));
    let failures: Vec<String> = rows.into_iter()
        .filter(|(_, got)| *got != Err("invalid receiver limit".to_string()))
        .map(|(name, got)| format!("{name}: {got:?}"))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_quiesced_estate_is_refused_before_the_limit_and_the_handle() {
    const NOW: i64 = 1_800_000_000_000;
    let policies = DerivationReceiverPolicies::default();
    let mut kit = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    store.storage().unwrap().open(&DerivationStore::schema_declaration()).unwrap();
    let handle = kit.open(store, OwnerCredentials::new("quiesced"), 0, 100).unwrap();
    kit.quiesce(&handle).unwrap();
    let quiesced = GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid }.to_string();
    let rows: [(&str, Result<(), String>); 4] = [
        ("reconcile, quiesced, limit 1", kit.reconcile_derived_artifacts(&handle, 1, NOW, &policies).map(|_| ())),
        ("reconcile, quiesced, limit 0", kit.reconcile_derived_artifacts(&handle, 0, NOW, &policies).map(|_| ())),
        ("rewind, quiesced", kit.rewind_derivation_acceptance(&handle).map(|_| ())),
        ("accept, quiesced", kit.accept_transferred_derivation(&handle, "absent", &policies, NOW).map(|_| ())),
    ];
    let failures: Vec<String> = rows.into_iter()
        .filter(|(_, got)| *got != Err(quiesced.clone()))
        .map(|(name, got)| format!("{name}: {got:?}"))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
