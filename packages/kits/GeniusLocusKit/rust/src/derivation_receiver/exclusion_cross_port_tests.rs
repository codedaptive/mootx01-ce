//! Qualification exclusion proofs across ports, split by behaviour; this file holds the
//! shared fixture readers.

use super::*;
use crate::derivations::received_json;
use crate::derivations::{DerivationAcceptancePolicy, DerivationDisposition, DerivationIdentity};
use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use super::fields::eq;
use crate::brain::fact_qualification_derivation::FactQualificationDerivation;
use crate::derivations::{DerivationCoverage, DerivationOutcome, DerivationResult, DerivationSourceSnapshot,
    DerivationStore, FactDerivationAdapter, SourceByteRange, SourceRevision, TypedFactProgress, WorkKey};
use fact_extraction_kit::FactShapeCatalog;
use locus_kit::drawer_store::DrawerStore as _;

mod fact_result_proof_tests;
mod base_key_tests;


fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../Tests/Fixtures/adr032033/P14-exclusion-cross-port.json")).unwrap()
}
fn text(f: &serde_json::Value) -> String { f["sourceText"].as_str().unwrap().into() }
fn revision(f: &serde_json::Value) -> SourceRevision {
    SourceRevision::new(f["estateId"].as_str().unwrap(), f["sourceId"].as_str().unwrap(),
        DerivationIdentity::content_digest(&text(f)), "content-kind:0")
}
/// The whole-source classifier work key both sections derive from.
fn base(f: &serde_json::Value) -> WorkKey {
    WorkKey::new(revision(f), FactQualificationDerivation::TASK_ID, FactQualificationDerivation::SEMANTIC_RECIPE_ID,
        FactShapeCatalog::CATALOG_ID, f["basePolicyRevision"].as_str().unwrap())
}
fn policies(f: &serde_json::Value) -> DerivationReceiverPolicies {
    let base = base(f);
    DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(&base.task_id, &base.semantic_recipe_id,
        &base.catalog_id, &base.target_policy_revision,
        BTreeMap::from([(f["classifierProfile"].as_str().unwrap().to_string(), 1)]))], vec![])
}

/// Rust's envelopes: a chunk negative over the first sentence, a template
/// selection over the rest, and the fact result citing both, its reason
/// written by `TypedFactProgress::coverage`.
fn rust_produced(f: &serde_json::Value) -> Vec<DerivationResult> {
    let (text, profile) = (text(f), f["classifierProfile"].as_str().unwrap());
    let n = text.len() as i64;
    let first = SourceByteRange::new(0, text.find(". ").unwrap() as i64 + 1);
    let shapes = vec!["birthday".to_string(), "work".to_string()];
    let negative = DerivationResult::new(FactQualificationDerivation::scoped_work_key(base(f), &shapes, &first),
        "rust-peer", "classifier-package", "classifier-recipe", profile, DerivationOutcome::FilteredNegative,
        DerivationCoverage::new(shapes.clone(), shapes.iter().map(|s| (s.clone(), vec![first.clone()])).collect(),
            vec![SourceByteRange::new(first.end, n)], true, Some(format!("qualification-scope-v1:{}:{}", first.start, first.end))),
        vec![], 1_000).unwrap();
    let rest = SourceByteRange::new(first.end, n);
    let all: Vec<String> = FactShapeCatalog::SHAPES.iter().map(|s| s.id.into()).collect();
    let selected = DerivationCoverage::new(all.clone(), all.iter().map(|s| (s.clone(), vec![rest.clone()])).collect(),
        vec![SourceByteRange::new(0, first.end)], true, Some(format!("template-selection-v1:{}",
            serde_json::to_string(&("p14-template-catalog", vec!["meeting-v1"], &rest)).unwrap())));
    let mut selection_work = base(f);
    selection_work.target_policy_revision = selected.template_selection_policy_revision(&selection_work.target_policy_revision).unwrap();
    let selection = DerivationResult::new(selection_work, "rust-peer", "classifier-package", "classifier-recipe", profile,
        DerivationOutcome::CompleteEmpty, selected, vec![], 1_001).unwrap();
    let mut progress = TypedFactProgress::default();
    progress.covered_ranges = vec![SourceByteRange::new(0, n)];
    let cited = negative.work_key.digest().unwrap();
    progress.qualified_excluded_shapes.insert(cited.clone(), shapes);
    progress.qualified_exclusion_ranges.insert(cited, vec![first]);
    // The receipt's stored (normalized) coverage, as `publish_template_selection` returns it.
    progress.template_selections.insert(selection.work_key.digest().unwrap(), selection.coverage.clone());
    let fact = DerivationResult::new(WorkKey::new(revision(f), FactDerivationAdapter::TASK_ID,
            FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID, FactShapeCatalog::CATALOG_ID,
            FactDerivationAdapter::typed_target_policy_revision()),
        "rust-peer", "extractor@1", "extractor-recipe", "extractor-profile", DerivationOutcome::CompleteEmpty,
        progress.coverage(), vec![], 1_002).unwrap();
    vec![negative, selection, fact]
}

/// A derivation store, the other port's receipts staged and accepted
/// through the policy the receiver derives, and its fact result.
fn accept_receipts(f: &serde_json::Value, envelopes: &[DerivationResult], accept: usize)
    -> (Arc<dyn Storage>, DerivationReceiverPolicies) {
    let drawers = locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap();
    let storage = drawers.storage().unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    let store = DerivationStore::new(storage.clone());
    let policies = policies(f);
    let snapshot = DerivationSourceSnapshot::new(revision(f), text(f), true, true);
    for receipt in &envelopes[..accept] {
        store.stage(receipt).unwrap();
        let policy = policies.policy(receipt).expect("a receipt the base policy derives");
        let prepared = store.prepare(&receipt.result_id, Some(&snapshot), &policy, None).unwrap().prepared.expect("ready");
        storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            assert_eq!(DerivationStore::commit(&prepared, &snapshot, tx.row_store().as_ref()).unwrap(), DerivationDisposition::Accepted);
            Ok(())
        }).unwrap();
    }
    (storage, policies)
}
