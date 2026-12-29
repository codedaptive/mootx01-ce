// codechi:test rit
// Transport keeps what the producer filed: mixed results stay retrievable, and
// inbound drawer rows carry this device's extraction bits.

use std::sync::atomic::Ordering;

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationDisposition, DerivationOutcome, DerivationStore}};
use locus_kit::{drawer_store::DrawerStore, fact_query::{FactQuery, FactSourceScope, FactSourceState}};
use persistence_kit::TypedValue;
use serde_json::Value;

use crate::p14_derivation_sync_support::*;

use super::support::{assert_no_echo, canonical_payload};

/// A peer row that must win over a receiver's local write uses this stamp: it
/// is newer than a local write stamped with the test's instant, or with any
/// clock before 2100.
const AHEAD_OF_LOCAL_WRITES: i64 = 4_102_444_800_000; // 2100-01-01T00:00:00Z

#[test]
fn mixed_results_remain_retrievable_after_transport() {
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("mixed", None);
    let result = DerivationStore::new(a.storage.clone()).result(&result_id).unwrap().unwrap();
    assert_eq!(result.outcome, DerivationOutcome::CompleteWithResults);
    let sender_payload = canonical_payload(&a, &result_id);
    let document: Value = serde_json::from_slice(&sender_payload).unwrap();
    assert_eq!(document["rejectionReasonCounts"], serde_json::json!({
        "duplicate_model_candidate": 2, "missing_required_verbatim_field": 1}));
    assert_eq!(document["facts"].as_array().unwrap().len(), 1);
    assert_eq!(rows(&a, "kg_facts").len(), 1);
    let mut sequence = 0;
    for table in ["nodes", "drawers", "derivation_results", "derivation_result_parts",
        "kg_facts", "fact_derivation_bindings", "kg_fact_canonical_values"] {
        send(&mut a, &mut b, table, &mut sequence);
    }
    assert!(visible(&b, &source_id).is_empty());
    assert_eq!(canonical_payload(&b, &result_id), sender_payload,
        "transport must preserve diagnostic counts without turning them into facts");
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
        DerivationDisposition::Accepted);
    let query = FactQuery { text_query: None, object: None, predicate: None,
        max_fact_sensitivity: None, exportable_facts_only: false, template_mask: None, review_state: None, event_after: None, event_before: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(),
        shape_id: Some("birthday".into()), predicate_ids: vec!["birthday_on".into()],
        subject: Some("Jack".into()), scope: FactSourceScope::Estate,
        source_states: [FactSourceState::Current].into_iter().collect(),
        assertion_kinds: ["asserted".into()].into_iter().collect(),
        polarities: ["positive".into()].into_iter().collect(),
        modalities: ["factual".into()].into_iter().collect(), limit: 10, cursor: None };
    let page = b.coordinator.query_facts(&b.handle, &query, None).unwrap();
    assert_eq!(page.facts.len(), 1);
    assert_eq!(page.facts[0].fact.subject, "Jack");
    assert_eq!(page.facts[0].canonical_value.normalized_value, fixture()["normalizedValue"].as_str().unwrap());
    assert_eq!(page.facts[0].fact.evidence_quote, fixture()["sourceText"].as_str().unwrap());
    assert_eq!(rows(&b, "kg_facts").len(), 1);
    assert_eq!(rows(&b, "kg_fact_canonical_values").len(), 1);
    assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
    assert_eq!(b.extractor.calls.load(Ordering::SeqCst), 0);
    assert_no_echo(&mut b);
}

/// Drawer bits 27, 28 and 29 are this device's on inbound sync, recomputed at LocusKit's inbound seam
/// (`InboundSyncStorage`) under this composition's `DerivationSyncStorage`: a
/// new row arrives owed whatever the peer encoded or settled, a refused peer
/// result leaves it owed, the same content arriving again keeps this device's
/// bits, and changed content is owed again. Swift twin:
/// `inboundDrawerRowsCarryThisDevicesExtractionBits`.
#[test]
fn inbound_drawer_rows_carry_this_devices_extraction_bits() {
    use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
    let (mut a, mut b, source_id, _result_id, _policies) = produced();
    let local = Flags::SPAN_INDEXED | Flags::FACTS_EXTRACTED | Flags::FACTS_REJECTED;
    let bits_b = |b: &Peer| b.store.get_drawer(&source_id).unwrap().unwrap().operational_bitmap;
    let producer = rows(&a, "drawers").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
    let producer_bits = match producer.get("operationalBitmap") {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, other => panic!("bitmap: {other:?}") };
    assert_ne!(producer_bits & Flags::FACTS_EXTRACTED, 0, "the producer settled the source");
    let mut sequence = 0;
    for table in ["nodes", "drawers"] { send(&mut a, &mut b, table, &mut sequence); }
    assert_eq!(bits_b(&b) & local, 0, "a new row is owed here, whatever the peer settled");
    assert!(rows(&b, "_fed_outbox").is_empty(), "the recompute never ships back");
    for table in ["derivation_results", "derivation_result_parts", "kg_facts", "fact_derivation_bindings",
        "kg_fact_canonical_values"] { send(&mut a, &mut b, table, &mut sequence); }
    let refusing = DerivationReceiverPolicies::new(vec![], vec![]);
    let refused = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW, &refusing).unwrap();
    assert!(refused.refused >= 1 && refused.accepted == 0);
    assert_eq!(bits_b(&b) & Flags::FACTS_EXTRACTED, 0, "a refused peer result leaves the source owed here");
    // This device settles the source itself; the peer's row then arrives again
    // with the same content and the peer's bits 27, 28 and 29. It also sets bit 26,
    // which passes through, so the row is seen to apply. The local write is
    // stamped with the test's instant NOW (2026), so the peer's rows use
    // AHEAD_OF_LOCAL_WRITES (2100) to outrank that write.
    assert_eq!(b.store.set_facts_extracted_at(&source_id, NOW).unwrap(), 1);
    let passes = 1i64 << 26;
    let mut peer = producer.clone();
    peer.values.insert("operationalBitmap".into(), TypedValue::Bitmap(producer_bits | local | passes));
    send_rows_at(&mut a, &mut b, "drawers", vec![peer.clone()], &mut sequence, AHEAD_OF_LOCAL_WRITES);
    assert_ne!(bits_b(&b) & passes, 0, "the peer's row applied");
    assert_eq!(bits_b(&b) & local, Flags::FACTS_EXTRACTED, "same content: this device's bits stay");
    let edited = match peer.get("content") { Some(TypedValue::Text(text)) => format!("{text} Edited."), other => panic!("content: {other:?}") };
    peer.values.insert("content".into(), TypedValue::Text(edited.clone()));
    send_rows_at(&mut a, &mut b, "drawers", vec![peer], &mut sequence, AHEAD_OF_LOCAL_WRITES);
    assert_eq!(b.store.get_drawer(&source_id).unwrap().unwrap().content, edited, "the edited row applied");
    assert_eq!(bits_b(&b) & local, 0, "changed content is owed here again");
}
