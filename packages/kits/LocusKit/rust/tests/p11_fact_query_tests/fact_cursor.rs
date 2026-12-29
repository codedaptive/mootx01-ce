// codechi:test zit
//! The fact cursor is filter-bound and expires when the snapshot changes.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceState;
use locus_kit::kg_fact::KGFact;
use locus_kit::kg_fact_operational::KGAssertionKind;

use super::support::*;

#[test]
fn fact_cursor_is_filter_bound_and_expires_when_snapshot_changes() {
    let seeded = seeded();
    let query = make_query(&["birthday_on", "works_at", "has_role"], None,
        &[FactSourceState::Current, FactSourceState::Superseded], &["asserted"], &["positive"],
        &["factual", "quoted"], 2);
    let first = seeded.estate.query_facts(&query, None).unwrap();
    let cursor = first.next_cursor.clone().expect("more than one page");
    let second_query = FactQuery { cursor: Some(cursor.clone()), ..query.clone() };
    let second = seeded.estate.query_facts(&second_query, None).expect("second page");
    let a = first.facts.last().unwrap();
    let b = second.facts.first().unwrap();
    assert!((a.source.source_id.as_str(), a.fact.id.as_str()) < (b.source.source_id.as_str(), b.fact.id.as_str()));

    let changed_filter = FactQuery { source_states: [FactSourceState::Current].into_iter().collect(),
        cursor: Some(cursor.clone()), ..query.clone() };
    assert!(seeded.estate.query_facts(&changed_filter, None).is_err(), "a cursor cannot cross filters");

    let source_id = &seeded.sources["work-current"];
    let source = seeded.store.get_drawer(source_id).unwrap().unwrap();
    let mut fact = KGFact::new("p11-work-role-late".into(), "Jacke".into(), "has_role".into(),
        "designer".into(), source.id.clone(), NOW + 100);
    fact.evidence_quote = source.content.clone();
    fact.evidence_start = 0;
    fact.evidence_end = source.content.chars().count() as i64;
    fact.evidence_start_utf8_byte = 0;
    fact.evidence_end_utf8_byte = source.content.len() as i64;
    fact.source_digest = digest(&source.content);
    seeded.estate.add_kg_fact(&fact).unwrap();
    let value = KGFactCanonicalValue { template_payload: None, source_attribution_proof: None, catalog_id: CATALOG.into(), catalog_digest: CATALOG_DIGEST.into(),
        shape_id: "work".into(), predicate_id: "has_role".into(), value_type: "text".into(),
        normalized_value: "designer".into(), temporal_precision: None, assertion_kind: KGAssertionKind::Asserted,
        polarity: "positive".into(), modality: "factual".into(), attribution: None, payload_version: 1 };
    let row_store = seeded.store.storage().unwrap().row_store();
    FactCanonicalValueStore::insert(row_store.as_ref(), &fact.id, &value).unwrap();
    let expired = FactQuery { cursor: Some(cursor), ..query };
    assert!(seeded.estate.query_facts(&expired, None).is_err(), "a changed candidate snapshot expires the cursor");
}
