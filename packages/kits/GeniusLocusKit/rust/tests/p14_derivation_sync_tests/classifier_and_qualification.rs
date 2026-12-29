// codechi:test rit
// Transferred classifier suggestions and qualification negatives, and recovery
// after a failed post-apply hook.

use std::{collections::BTreeSet, sync::{Arc, atomic::{AtomicUsize, Ordering}}};

use convergence_kit::SyncError;
use genius_locus_kit::derivations::{DerivationDisposition, DerivationOutcome, DerivationStore};
use locus_kit::drawer_store::DrawerStore;

use crate::p14_derivation_sync_support::*;

use super::support::{assert_no_echo, respell_source};

#[test]
fn transferred_classifier_suggestion_is_reviewable_without_scorer_and_does_not_change_filing() {
    // The source is held in the other spelling of its id (LOCUSKIT_SPEC § ID binding).
    for respelled in [false, true] {
        let (mut a, mut b, source_id, result_id, policies) = produced_kind("lattice", None);
        let mut sequence = 0;
        let (catalog, policy) = lattice_profile();
        for table in ["derivation_result_parts", "derivation_results", "nodes", "drawers"] {
            send(&mut a, &mut b, table, &mut sequence);
        }
        if respelled {
            respell_source(&b, &source_id);
            assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
                DerivationDisposition::Accepted, "the result's source id finds the row held in the other spelling");
            continue;
        }
        assert!(b.coordinator.review_lattice_scores(&b.handle, std::slice::from_ref(&source_id), &catalog, &policy).unwrap().is_empty());
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
            DerivationDisposition::Accepted);
        let suggestions = b.coordinator.review_lattice_scores(&b.handle, std::slice::from_ref(&source_id), &catalog, &policy).unwrap();
        assert_eq!(suggestions.len(), 1);
        assert_eq!(suggestions[0].suggested_code, fixture()["suggestedCode"].as_str().unwrap());
        assert_eq!(b.store.get_drawer(&source_id).unwrap().unwrap().udc_code, fixture()["currentCode"].as_str().unwrap());
        assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 0);
        assert_no_echo(&mut b);
    }
}

#[test]
fn transferred_qualification_negative_settles_only_qualification_without_extraction_success() {
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("negative", None);
    let producer = DerivationStore::new(a.storage.clone()).result(&result_id).unwrap().unwrap();
    assert_eq!(producer.outcome, DerivationOutcome::FilteredNegative);
    assert!(producer.artifact_refs.is_empty());
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 0);
    let mut sequence = 0;
    for table in ["derivation_results", "nodes", "drawers"] { send(&mut a, &mut b, table, &mut sequence); }
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    assert_eq!(DerivationStore::new(b.storage.clone()).accepted(&producer.work_key).unwrap().unwrap().outcome,
        DerivationOutcome::FilteredNegative);
    assert!(rows(&b, "kg_facts").is_empty());
    assert!(rows(&b, "derivation_result_parts").is_empty());
    assert!(!b.store.get_drawer(&source_id).unwrap().unwrap().are_facts_extracted());
    assert_no_echo(&mut b);
}

#[test]
fn failed_post_apply_hook_keeps_artifacts_and_local_recovery_needs_no_new_pull_or_outbox_echo() {
    let hook_calls = Arc::new(AtomicUsize::new(0));
    let captured_calls = hook_calls.clone();
    let hook = Arc::new(move |_: &convergence_kit::types::AppliedBatch| {
        captured_calls.fetch_add(1, Ordering::SeqCst);
        Err(SyncError::TransportFailure { detail: "p14 injected hook interruption".into() })
    });
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("facts", Some(hook));
    let tables = manifest().tables.into_iter().map(|table| table.name).collect::<BTreeSet<_>>();
    for table in ["derivation_results", "derivation_result_parts", "kg_facts", "fact_derivation_bindings", "kg_fact_canonical_values"] {
        assert!(tables.contains(table));
    }
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(hook_calls.load(Ordering::SeqCst), 7);
    assert_eq!(DerivationStore::new(b.storage.clone()).result(&result_id).unwrap(),
        DerivationStore::new(a.storage.clone()).result(&result_id).unwrap());
    assert!(visible(&b, &source_id).is_empty());
    // Deliberately no pull between failure and recovery: a quiet transport cannot strand work.
    let report = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW, &policies).unwrap();
    assert_eq!(report.accepted, 1);
    assert_eq!(report.invalid, 0);
    assert_eq!(visible(&b, &source_id).len(), 1);
    b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW + 1, &policies).unwrap();
    assert_eq!(rows(&b, "derivation_acceptance").len(), 1);
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
    assert_no_echo(&mut b);
}
