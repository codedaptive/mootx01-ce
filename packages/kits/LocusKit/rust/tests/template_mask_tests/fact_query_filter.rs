// codechi:test rit
//! The fact query's template mask and review-state filters, and how each binds the page cursor.
//! `Seeded` and its builders serve only these tests, so they stay here, not in support.rs.

use std::{collections::BTreeMap, sync::Arc};

use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    error::LocusKitError, estate::Estate, estate_types::{LatticeAnchor, OwnerCredentials},
    fact_enumeration::FactCanonicalValueStore, frames::CaptureFrame, kg_fact::KGFact, kg_fact_operational::KGAssertionKind};
use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState, KGFactCanonicalValue, KGFactReviewState, KGFactTemplatePayload};

use super::support::*;

const CATALOG: &str = "fact-shapes-development-v1";
const CATALOG_DIGEST: &str = "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec";

struct Seeded { estate: Estate, ids: BTreeMap<&'static str, String> }

fn digest(text: &str) -> String {
    substrate_kernel::sha256::hash(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Three facts on three sources: an occupation template fact (bit 9), a
/// birthday template fact (bit 2), both canonical payload version 3, and a
/// plain payload-version-1 fact with no template. `provisional` names the rows
/// stored with `is_provisional` set; their payloads carry confidence 0.9 and
/// finder confidence 0.75.
fn seeded() -> Seeded { seeded_with(&[]) }

fn seeded_with(provisional: &[&str]) -> Seeded {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage = store.storage().unwrap();
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("template-mask"), None).unwrap();
    let rows: [(&'static str, &str, &str, &str, &str, &str, Option<i64>, Option<&str>); 3] = [
        ("occupation", "Ann works at Acme.", "ann", "works_at", "acme", "work", Some(9), Some("occupation")),
        ("birthday", "Ann's birthday is June 14.", "ann", "birthday_on", "june 14", "birthday", Some(2), Some("birthday")),
        ("plain", "Ann lives in Oslo.", "ann", "lives_in", "oslo", "residence", None, None),
    ];
    let mut ids = BTreeMap::new();
    for (index, (key, text, subject, predicate, object, shape, bit, template)) in rows.into_iter().enumerate() {
        let drawer = estate.capture(CaptureFrame::new(text, CaptureChannel::Typed, &format!("mask-{key}"),
            LatticeAnchor::udc("004"), "mask-fixture", "mask-test"), NOW + index as i64).unwrap();
        let mut fact = KGFact::new(format!("mask-{key}"), subject.into(), predicate.into(), object.into(), drawer.id.clone(), NOW);
        fact.added_by = "mask-fixture".into();
        fact.evidence_quote = text.into();
        fact.evidence_start = 0;
        fact.evidence_end = text.chars().count() as i64;
        fact.evidence_start_utf8_byte = 0;
        fact.evidence_end_utf8_byte = text.len() as i64;
        fact.source_digest = digest(text);
        fact.extractor_provider_id = "fixture".into();
        fact.extractor_model_id = "fixture".into();
        fact.extractor_model_version = "1".into();
        fact.extraction_schema_version = "mask-v1".into();
        fact.template_bitmap = bit.and_then(|b| KGFact::template_bitmap_for_bits(&[b])).unwrap_or(0);
        if provisional.contains(&key) { fact.operational_bitmap = KGFact::PROVISIONAL_MASK; }
        estate.add_kg_fact(&fact).unwrap();
        let payload = template.map(|t| KGFactTemplatePayload { template: t.into(), variant: None, parent: "Test".into(),
            fields: [("subject".to_string(), "Ann".to_string())].into(), conversation_date: None, speaker: None,
            source_row_id: "r#0".into(), library_digest: "d".into(), bit,
            confidence: provisional.contains(&key).then_some(0.9), finder_confidence: provisional.contains(&key).then_some(0.75) });
        let value = KGFactCanonicalValue { payload_version: if payload.is_some() { 3 } else { 1 }, template_payload: payload,
            source_attribution_proof: None, catalog_id: CATALOG.into(), catalog_digest: CATALOG_DIGEST.into(),
            shape_id: shape.into(), predicate_id: predicate.into(), value_type: "text".into(),
            normalized_value: object.into(), temporal_precision: None, assertion_kind: KGAssertionKind::Asserted,
            polarity: "positive".into(), modality: "factual".into(), attribution: None };
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &value).unwrap();
        ids.insert(key, fact.id);
    }
    Seeded { estate, ids }
}

fn query(mask: Option<i64>, limit: usize, cursor: Option<String>) -> FactQuery {
    FactQuery { catalog_id: CATALOG.into(), shape_id: None,
        predicate_ids: vec!["works_at".into(), "birthday_on".into(), "lives_in".into()], subject: None,
        text_query: None, max_fact_sensitivity: None, exportable_facts_only: false, object: None, predicate: None,
        template_mask: mask, review_state: None, event_after: None, event_before: None, scope: FactSourceScope::Estate, source_states: [FactSourceState::Current].into(),
        assertion_kinds: ["asserted".to_string()].into(), polarities: ["positive".to_string()].into(),
        modalities: ["factual".to_string(), "quoted".to_string()].into(), limit, cursor }
}

fn ids(page: &locus_kit::fact_query::FactQueryPage) -> Vec<String> {
    let mut out: Vec<String> = page.facts.iter().map(|r| r.fact.id.clone()).collect();
    out.sort();
    out
}

#[test]
fn template_facts_enumerate_and_the_mask_admits_any_of_bits_only() {
    let s = seeded();
    let all = s.estate.query_facts(&query(None, 16, None), None).unwrap();
    let mut every: Vec<String> = s.ids.values().cloned().collect();
    every.sort();
    assert_eq!(ids(&all), every);
    let occupation = s.estate.query_facts(&query(Some(1 << 9), 16, None), None).unwrap();
    assert_eq!(ids(&occupation), vec![s.ids["occupation"].clone()]);
    assert_eq!(occupation.facts[0].fact.template_bits(), vec![9]);
    let either = s.estate.query_facts(&query(Some((1 << 9) | (1 << 2)), 16, None), None).unwrap();
    let mut want = vec![s.ids["occupation"].clone(), s.ids["birthday"].clone()];
    want.sort();
    assert_eq!(ids(&either), want);
    assert!(s.estate.query_facts(&query(Some(1 << 30), 16, None), None).unwrap().facts.is_empty());
    for bad in [0, -1] {
        assert!(matches!(s.estate.query_facts(&query(Some(bad), 16, None), None), Err(LocusKitError::InvalidContent(_))));
    }
}

fn review(state: Option<KGFactReviewState>, limit: usize, cursor: Option<String>) -> FactQuery {
    FactQuery { review_state: state, ..query(None, limit, cursor) }
}

#[test]
fn the_review_state_filters_on_the_provisional_bit_binds_the_cursor_and_follows_an_accept() {
    let s = seeded_with(&["occupation", "birthday"]);
    assert_eq!(s.estate.query_facts(&review(None, 16, None), None).unwrap().facts.len(), 3);
    let provisional = s.estate.query_facts(&review(Some(KGFactReviewState::Provisional), 16, None), None).unwrap();
    let mut want = vec![s.ids["occupation"].clone(), s.ids["birthday"].clone()];
    want.sort();
    assert_eq!(ids(&provisional), want);
    assert!(provisional.facts.iter().all(|r| r.fact.is_provisional()));
    let payload = provisional.facts[0].canonical_value.template_payload.as_ref().unwrap();
    assert_eq!((payload.confidence, payload.finder_confidence), (Some(0.9), Some(0.75)));
    assert_eq!(ids(&s.estate.query_facts(&review(Some(KGFactReviewState::Accepted), 16, None), None).unwrap()),
        vec![s.ids["plain"].clone()]);
    let first = s.estate.query_facts(&review(Some(KGFactReviewState::Provisional), 1, None), None).unwrap();
    let cursor = first.next_cursor.clone().unwrap();
    assert!(s.estate.query_facts(&review(Some(KGFactReviewState::Accepted), 1, Some(cursor.clone())), None).is_err(),
        "a changed review state must invalidate the page cursor");
    s.estate.accept_kg_fact(&s.ids["occupation"], "reviewer", NOW).unwrap();
    assert_eq!(ids(&s.estate.query_facts(&review(Some(KGFactReviewState::Provisional), 16, None), None).unwrap()),
        vec![s.ids["birthday"].clone()]);
    let mut accepted = vec![s.ids["plain"].clone(), s.ids["occupation"].clone()];
    accepted.sort();
    assert_eq!(ids(&s.estate.query_facts(&review(Some(KGFactReviewState::Accepted), 16, None), None).unwrap()), accepted);
    assert!(s.estate.query_facts(&review(Some(KGFactReviewState::Provisional), 1, Some(cursor)), None).is_err(),
        "an accept changes a review-state query's snapshot, so its old cursor expires");
}

#[test]
fn the_template_mask_binds_the_cursor() {
    let s = seeded();
    let both = Some((1 << 9) | (1 << 2));
    let first = s.estate.query_facts(&query(both, 1, None), None).unwrap();
    let cursor = first.next_cursor.clone().unwrap();
    let second = s.estate.query_facts(&query(both, 1, Some(cursor.clone())), None).unwrap();
    assert_eq!(second.facts.len(), 1);
    assert_ne!(second.facts[0].fact.id, first.facts[0].fact.id);
    assert!(s.estate.query_facts(&query(Some(1 << 9), 1, Some(cursor)), None).is_err());
}
