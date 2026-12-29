// codechi:test rit
// Bindings: a refreshed row beside its previous binding is repaired, and a row
// bound to another work key is never taken over.

use std::{collections::BTreeMap, sync::Arc, time::{SystemTime, UNIX_EPOCH}};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationAcceptancePolicy, DerivationDisposition, DerivationStore}};
use locus_kit::{drawer_store::DrawerStore, kg_fact::KGFact};
use persistence_kit::TypedValue;
use serde_json::Value;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::{a_quality, canonical_payload};

/// Swift: `refreshedRowBesidePreviousBindingIsRepaired`. B first receives the
/// refreshed fact row (its marker names the new result) beside the binding as it
/// was before the refresh; it still accepts the new result and repairs the binding.
#[test]
fn a_refreshed_row_beside_the_previous_binding_is_repaired() {
    let (mut a, mut b, source_id, result_id, _policies) = produced();
    let mut second = BirthdayExtractor::new();
    second.spec.model_id = "birthday-second".into();
    second.confidence = 0.65;
    a.coordinator.activate_fact_extractor(Arc::new(second), "p14-second-recipe", &a.handle).unwrap();
    assert_eq!(a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW + 10_000).unwrap().completed_sources, 1);
    let refreshed = a.coordinator.accepted_fact_derivation(&a.handle, &source_id).unwrap().unwrap();
    // Delivered whole, then the binding's first arrival on B is set to the
    // earlier one: each table syncs on its own and the first arrival wins.
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 - 1_000;
    let mut sequence = 0;
    for table in ["nodes", "drawers", "derivation_results", "derivation_result_parts", "kg_facts",
        "fact_derivation_bindings", "kg_fact_canonical_values"] {
        let primary = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
        for values in rows(&a, table) {
            let key = match values.get(primary).unwrap() {
                TypedValue::Uuid(id) => *id,
                TypedValue::Text(id) => Uuid::parse_str(id).expect("sync key must be UUID"),
                other => panic!("unexpected sync key: {other:?}"),
            };
            sequence += 1;
            a.engine.enqueue(SyncRecord::new(table, SyncEventKind::Insert, key,
                Some(SyncValueMap::from_typed(values.values)), HLC { physical_time: millis,
                    logical_count: sequence, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
        }
    }
    a.engine.push().unwrap();
    b.engine.pull().unwrap();
    let binding = |peer: &Peer| rows(peer, "fact_derivation_bindings").into_iter().next().unwrap();
    let mut earlier = binding(&b).values;
    earlier.insert("result_id".into(), TypedValue::Text(result_id.clone()));
    b.storage.row_store().upsert("fact_derivation_bindings", earlier, &["id".into()]).unwrap();
    assert_eq!(binding(&b).get("result_id"), Some(&TypedValue::Text(result_id.clone())));
    let work = refreshed.work_key.clone();
    let ranks = BTreeMap::from([(a_quality(&a, &result_id), 1), (refreshed.quality_profile_id.clone(), 2)]);
    let policies = DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(work.task_id,
        work.semantic_recipe_id, work.catalog_id, work.target_policy_revision, ranks)], vec![]);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &refreshed.result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    assert_eq!(binding(&b).get("result_id"), Some(&TypedValue::Text(refreshed.result_id.clone())));
    assert_eq!(visible(&b, &source_id).len(), 1, "served under the new result");
    let fact_id = visible(&b, &source_id)[0].id.clone();
    let reasons: Vec<String> = b.store.audit_events_for_row(&fact_id).unwrap().into_iter().filter_map(|event| event.reason)
        .filter(|reason| reason.starts_with("refreshed by grounded extraction generation")).collect();
    assert_eq!(reasons.len(), 1);
    assert!(reasons[0].contains(&format!("result {} -> {},", result_id, refreshed.result_id)),
        "the reason names the stale binding the repair moved: {}", reasons[0]);
}

/// Swift: `rowOfAnotherWorkKeyIsNotTakenOver`. A row whose binding names a
/// result of another work key is never taken over: the receiver waits, and
/// LocusKit refuses the refresh even when the callback accepts.
#[test]
fn a_row_bound_to_another_work_key_is_not_taken_over() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    let mut other = rows(&b, "fact_derivation_bindings").into_iter().next().unwrap().values;
    other.insert("result_id".into(), TypedValue::Text("other-work-key-result".into()));
    other.insert("work_key_digest".into(), TypedValue::Text("other-work-key".into()));
    b.storage.row_store().upsert("fact_derivation_bindings", other, &["id".into()]).unwrap();
    let before: Vec<_> = rows(&b, "kg_facts").into_iter().map(|row| row.values).collect();
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW).unwrap(),
        DerivationDisposition::Waiting);
    let result = DerivationStore::new(b.storage.clone()).result(&result_id).unwrap().unwrap();
    let payload: Value = serde_json::from_slice(&canonical_payload(&b, &result_id)).unwrap();
    let facts: Vec<KGFact> = payload["facts"].as_array().unwrap().iter().map(|value| {
        let text = |key: &str| value[key].as_str().unwrap_or("").to_owned();
        let mut fact = KGFact::new(text("id"), text("subject"), text("predicate"), text("object"), text("sourceDrawerID"), NOW);
        fact.evidence_quote = text("evidenceQuote"); fact.source_digest = text("sourceDigest");
        fact
    }).collect();
    let context = locus_kit::fact_derivation_binding::FactDerivationPublicationContext::new(&result_id,
        result.work_key.digest().unwrap(), result.work_key.source_revision.digest().unwrap(), 0);
    let mut accept = |_: &dyn persistence_kit::RowStore, _: &locus_kit::fact_derivation_binding::FactDerivationSourceGuard|
        Ok(locus_kit::fact_derivation_binding::FactDerivationPublicationDecision::Publish);
    let refused = b.store.refresh_transferred_facts(&source_id, &facts, NOW, &context, &mut accept);
    assert!(matches!(refused, Err(locus_kit::error::LocusKitError::InvalidContent(ref reason))
        if reason == "transferred fact bound to another work key"), "{refused:?}");
    assert_eq!(rows(&b, "kg_facts").into_iter().map(|row| row.values).collect::<Vec<_>>(), before);
    assert_eq!(rows(&b, "fact_derivation_bindings")[0].get("work_key_digest"), Some(&TypedValue::Text("other-work-key".into())));
}
