// codechi:test rit
// Duplicate transport and restart keep one projection, a stronger empty result
// replaces machine facts only, and a corrupt part is invalid.

use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::Ordering};

use convergence_kit::SyncEngine;
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationAcceptancePolicy, DerivationDisposition, DerivationOutcome, DerivationResult, DerivationStore}};
use locus_kit::{drawer_store::DrawerStore, kg_fact::KGFact};
use persistence_kit::TypedValue;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::{assert_no_echo, restart};

#[test]
fn duplicate_transport_and_restart_preserve_one_accepted_projection_without_echo() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let expected: BTreeSet<_> = visible(&b, &source_id).into_iter().map(|fact| fact.id).collect();
    assert_eq!(expected.len(), 1);
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Retained);
    restart(&mut b);
    assert_eq!(b.engine.pull().unwrap().pulled, 0);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Retained);
    assert_eq!(visible(&b, &source_id).into_iter().map(|fact| fact.id).collect::<BTreeSet<_>>(), expected);
    assert_eq!(rows(&b, "derivation_acceptance").len(), 1);
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
    assert_no_echo(&mut b);
}

#[test]
fn stronger_complete_empty_preserves_manual_facts_and_weaker_late_results_cannot_restore_machine_facts() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let mut manual = KGFact::new(Uuid::new_v4().to_string(), "Jack".into(), "human-note".into(),
        "confirmed manually".into(), source_id.clone(), NOW);
    manual.added_by = "human".into();
    b.store.add_kg_fact(&manual).unwrap();
    let prior = DerivationStore::new(a.storage.clone()).result(&result_id).unwrap().unwrap();
    let higher = "p14-higher-qualified";
    let empty = DerivationResult::new(prior.work_key.clone(), "desktop", "empty@1", "empty-v1", higher,
        DerivationOutcome::CompleteEmpty, prior.coverage.clone(), vec![], prior.created_at + 1).unwrap();
    // Stage through the production store with transport stopped, then explicitly deliver that immutable row.
    a.engine.disable().unwrap();
    DerivationStore::new(a.storage.clone()).stage(&empty).unwrap();
    let outbound_manifest = peer_manifest(&a);
    a.engine.enable(outbound_manifest, a.sync_storage.clone()).unwrap();
    let result_rows = rows(&a, "derivation_results").into_iter().filter(|row|
        row.get("id") == Some(&TypedValue::Text(empty.result_id.clone()))).collect();
    send_rows(&mut a, &mut b, "derivation_results", result_rows, &mut sequence);
    let work = &empty.work_key;
    let stronger = DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(
        work.task_id.clone(), work.semantic_recipe_id.clone(), work.catalog_id.clone(),
        work.target_policy_revision.clone(), BTreeMap::from([(prior.quality_profile_id.clone(), 1), (higher.into(), 2)]))], vec![]);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &empty.result_id, &stronger,NOW).unwrap(),
        DerivationDisposition::Accepted);
    assert!(visible(&b, &source_id).is_empty());
    let source_fact_ids = |peer: &Peer| peer.store.all_kg_facts().unwrap().into_iter()
        .filter(|fact| fact.source_drawer_id == source_id).map(|fact| fact.id).collect::<BTreeSet<_>>();
    assert_eq!(source_fact_ids(&b), BTreeSet::from([manual.id.clone()]));
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &stronger,NOW).unwrap(),
        DerivationDisposition::Retained);
    assert_eq!(DerivationStore::new(b.storage.clone()).accepted(work).unwrap().unwrap().result_id, empty.result_id);
    assert!(rows(&b, "kg_facts").len() >= 2, "machine history survives replacement");
    restart(&mut b);
    assert_eq!(b.engine.pull().unwrap().pulled, 0);
    assert_eq!(source_fact_ids(&b), BTreeSet::from([manual.id]));
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn corrupt_transported_part_is_invalid_and_cannot_become_an_empty_extraction() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    for table in ["nodes", "drawers", "derivation_results", "kg_facts", "fact_derivation_bindings", "kg_fact_canonical_values"] {
        send(&mut a, &mut b, table, &mut sequence);
    }
    let mut parts = rows(&a, "derivation_result_parts");
    assert_eq!(parts.len(), 1);
    parts[0].values.insert("payload".into(), TypedValue::Blob(b"corrupt".to_vec()));
    send_rows(&mut a, &mut b, "derivation_result_parts", parts, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Invalid);
    assert!(visible(&b, &source_id).is_empty());
    assert!(rows(&b, "derivation_acceptance").is_empty());
    assert_no_echo(&mut b);
}
