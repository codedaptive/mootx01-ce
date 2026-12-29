// codechi:test rit
// The trusted worker file: the product transport hook loads it, and it needs
// an explicit baseline and refuses a substituted package.

use std::sync::{Arc, Mutex, atomic::Ordering};

use convergence_kit::SyncEngine;
use genius_locus_kit::{EstateCoordinator,
    derivation_receiver_configuration::DerivationReceiverConfiguration,
    preferred_worker::QualifiedWorkerProfile,
    derivations::{DerivationDisposition, DerivationResult, DerivationStore}};
use persistence_kit::TypedValue;
use serde_json::Value;

use crate::p14_derivation_sync_support::*;

use super::support::assert_no_echo;

fn local_receiver_document(result: &DerivationResult, rank: i64) -> Value {
    let profile = QualifiedWorkerProfile { task_id: result.work_key.task_id.clone(),
        language: "en".into(), shape_ids: result.coverage.requested_shape_ids.iter().cloned().collect(),
        package_id: result.package_id.clone(), provider_recipe_id: result.provider_recipe_id.clone(),
        contract_version: 1, quality_profile_id: result.quality_profile_id.clone(), rank };
    // The same deployment document also carries P15 scheduling fields; receiver loading ignores them.
    serde_json::json!({"language": "en", "catalog": [profile], "localDeviceID": "receiver",
        "authorizedScopeRef": "p14-fixture", "resourceClass": "mobile"})
}

#[test]
fn product_transport_hook_loads_trusted_worker_file_and_recovers_without_receiver_models() {
    let (mut a, mut b, source_id, result_id, _) = produced();
    let result = DerivationStore::new(a.storage.clone()).result(&result_id).unwrap().unwrap();
    // The configuration directory goes when the test ends, pass or panic.
    let directory = crate::scratch::ScratchDir::new("p14-receiver");
    let path = directory.join("qualified-workers.json");
    std::fs::write(&path, serde_json::to_vec(&local_receiver_document(&result, 1)).unwrap()).unwrap();
    // This is the deployment file loader used by product bridge and daemon startup.
    let loaded = DerivationReceiverConfiguration::load(&directory);
    let policies = loaded.unwrap().expect("local receiver configuration").policies;
    let coordinator = Arc::new(Mutex::new(std::mem::replace(&mut b.coordinator, EstateCoordinator::new())));
    b.engine.disable().unwrap();
    let installed = policies.install(peer_manifest(&b), coordinator.clone(), b.handle);
    assert!(installed.post_apply_integrity_hook.is_some());
    b.engine.enable(installed, b.sync_storage.clone()).unwrap();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(visible(&b, &source_id).len(), 1, "transport invokes the product receiver closure");
    // Explicit ambient recovery remains usable when transport has no additional rows.
    policies.recover(&coordinator.lock().unwrap(), &b.handle, NOW + 1).unwrap();
    assert_eq!(DerivationStore::new(b.storage.clone()).accepted(&result.work_key).unwrap().unwrap().result_id, result_id);
    assert_eq!(rows(&b, "derivation_acceptance").len(), 1);
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
    assert_no_echo(&mut b);
}

#[test]
// slow: produced() captures through the coordinator, whose SSC facts write reaches eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn trusted_configuration_requires_explicit_baseline_and_rejects_same_profile_package_substitution() {
    let (mut a, mut b, source_id, result_id, _) = produced();
    let result = DerivationStore::new(a.storage.clone()).result(&result_id).unwrap().unwrap();
    let mut document = local_receiver_document(&result, 0);
    let denied = DerivationReceiverConfiguration::from_json(&serde_json::to_vec(&document).unwrap()).unwrap();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &denied.policies,NOW).unwrap(),
        DerivationDisposition::Refused, "rank zero requires local baseline permission");
    assert!(visible(&b, &source_id).is_empty());
    document["allowBaselineReceiverProfiles"] = Value::Bool(true);
    let approved = DerivationReceiverConfiguration::from_json(&serde_json::to_vec(&document).unwrap()).unwrap();
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &approved.policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let replacement = DerivationResult::new(result.work_key.clone(), "remote", "unapproved-package",
        result.provider_recipe_id.clone(), result.quality_profile_id.clone(), result.outcome,
        result.coverage.clone(), result.artifact_refs.clone(), result.created_at + 1).unwrap();
    a.engine.disable().unwrap();
    DerivationStore::new(a.storage.clone()).stage(&replacement).unwrap();
    let outbound_manifest = peer_manifest(&a);
    a.engine.enable(outbound_manifest, a.sync_storage.clone()).unwrap();
    let replacement_rows = rows(&a, "derivation_results").into_iter().filter(|row|
        row.get("id") == Some(&TypedValue::Text(replacement.result_id.clone()))).collect();
    send_rows(&mut a, &mut b, "derivation_results", replacement_rows, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &replacement.result_id, &approved.policies,NOW).unwrap(),
        DerivationDisposition::Refused, "matching quality-profile ID does not authorize a different package");
    assert_eq!(DerivationStore::new(b.storage.clone()).accepted(&result.work_key).unwrap().unwrap().result_id, result_id);
    assert_eq!(visible(&b, &source_id).len(), 1);
    assert_no_echo(&mut b);
}
