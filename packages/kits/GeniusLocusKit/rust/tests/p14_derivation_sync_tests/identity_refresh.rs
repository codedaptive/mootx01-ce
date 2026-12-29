// codechi:test rit
// A producer's identity refresh reaches a peer that holds the row.

use std::{collections::BTreeMap, sync::Arc, time::{SystemTime, UNIX_EPOCH}};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use convergence_kit::record::SyncValueMap;
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationAcceptancePolicy, DerivationDisposition}};
use locus_kit::{drawer_store::DrawerStore, fact_enumeration::FactCanonicalValueStore};
use persistence_kit::{StorageRow, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

use super::support::a_quality;

/// Swift: `identityRefreshReachesAPeerHoldingTheRow`. The producer's in-place
/// refresh never reaches a peer that holds the row (the fact, binding and
/// canonical rows sync append-only); the new result does, and the peer
/// refreshes its own copy when it accepts it (CONVERGENCEKIT_SPEC I-14).
#[test]
fn a_producers_identity_refresh_reaches_a_peer_that_holds_the_row() {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let before = visible(&b, &source_id);
    assert_eq!(before.len(), 1);
    let id = before[0].id.clone();
    assert_eq!((before[0].operational_bitmap >> 10) & 7, 6, "certain");

    // A re-extracts under a new recipe: the same claim at a lower confidence.
    let mut second = BirthdayExtractor::new();
    second.spec.model_id = "birthday-second".into();
    second.confidence = 0.65;
    a.coordinator.activate_fact_extractor(Arc::new(second), "p14-second-recipe", &a.handle).unwrap();
    assert_eq!(a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW + 10_000).unwrap().completed_sources, 1);
    let refreshed = a.coordinator.accepted_fact_derivation(&a.handle, &source_id).unwrap().unwrap();
    assert_ne!(refreshed.result_id, result_id);
    assert_eq!(visible(&a, &source_id).iter().map(|fact| fact.id.clone()).collect::<Vec<_>>(), vec![id.clone()],
        "the producer kept the id");

    // Ship the new result and parts, and the refreshed fact, binding and
    // canonical value. The last three already exist on B, which keeps its own
    // copies (append-only).
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 - 1_000;
    let keyed = |row: &StorageRow, column: &str, value: &str| row.get(column) == Some(&TypedValue::Text(value.into()));
    for (table, column, value) in [("derivation_results", "id", refreshed.result_id.as_str()),
        ("derivation_result_parts", "result_id", refreshed.result_id.as_str()), ("kg_facts", "id", id.as_str()),
        ("fact_derivation_bindings", "id", id.as_str()), ("kg_fact_canonical_values", "fact_id", id.as_str())] {
        let primary = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
        for values in rows(&a, table).into_iter().filter(|row| keyed(row, column, value)) {
            let key = match values.get(primary).unwrap() {
                TypedValue::Uuid(id) => *id,
                TypedValue::Text(id) => Uuid::parse_str(id).expect("sync key must be UUID"),
                other => panic!("unexpected sync key: {other:?}"),
            };
            sequence += 1;
            a.engine.enqueue(SyncRecord::new(table, SyncEventKind::Update, key,
                Some(SyncValueMap::from_typed(values.values)), HLC { physical_time: millis,
                    logical_count: sequence as i32, node_id: 14 }, manifest().schema_version, KIT)).unwrap();
        }
    }
    a.engine.push().unwrap();
    b.engine.pull().unwrap();
    assert!(rows(&b, "derivation_results").iter().any(|row| keyed(row, "id", &refreshed.result_id)));
    let stale = rows(&b, "kg_facts").into_iter().find(|row| keyed(row, "id", &id)).unwrap();
    assert!(keyed(&stale, "derivation_result_id", &result_id), "B still holds its own, unrefreshed copy");

    // B's stored canonical value differs from the new artifact's, so the
    // refresh must rewrite it (the canonical half of "the new confidence").
    let mut altered = FactCanonicalValueStore::values(b.storage.row_store().as_ref(), std::slice::from_ref(&id)).unwrap()
        .remove(&id).unwrap();
    altered.normalized_value = "June 21".into();
    FactCanonicalValueStore::insert(b.storage.row_store().as_ref(), &id, &altered).unwrap();

    let work = refreshed.work_key.clone();
    let ranks = BTreeMap::from([(a_quality(&a, &result_id), 1), (refreshed.quality_profile_id.clone(), 2)]);
    let policies = DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(work.task_id,
        work.semantic_recipe_id, work.catalog_id, work.target_policy_revision, ranks)], vec![]);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &refreshed.result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let canonical = |peer: &Peer| FactCanonicalValueStore::values(peer.storage.row_store().as_ref(), std::slice::from_ref(&id))
        .unwrap().remove(&id);
    assert_eq!(canonical(&b), canonical(&a), "the refresh writes the artifact's canonical value");
    let after = visible(&b, &source_id);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].id, id);
    assert_eq!((after[0].operational_bitmap >> 10) & 7, 2, "medium");
    assert_eq!(after[0].extractor_model_id, "birthday-second");
    let row = rows(&b, "kg_facts").into_iter().find(|row| keyed(row, "id", &id)).unwrap();
    assert!(keyed(&row, "derivation_result_id", &refreshed.result_id));
    let binding = rows(&b, "fact_derivation_bindings").into_iter().find(|row| keyed(row, "id", &id)).unwrap();
    assert!(keyed(&binding, "result_id", &refreshed.result_id));
    let events: Vec<_> = b.store.audit_events_for_row(&id).unwrap().into_iter()
        .filter(|event| event.reason.as_deref().is_some_and(|reason| reason.starts_with("refreshed by grounded extraction generation")))
        .collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor, "derivation-receiver");
    // A second delivery of the same result is retained and writes nothing.
    let settled: Vec<_> = rows(&b, "kg_facts").into_iter().map(|row| row.values).collect();
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &refreshed.result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Retained);
    assert_eq!(rows(&b, "kg_facts").into_iter().map(|row| row.values).collect::<Vec<_>>(), settled);
    assert_eq!(b.store.audit_events_for_row(&id).unwrap().into_iter()
        .filter(|event| event.reason.as_deref().is_some_and(|reason| reason.starts_with("refreshed by grounded extraction generation")))
        .count(), 1);
}
