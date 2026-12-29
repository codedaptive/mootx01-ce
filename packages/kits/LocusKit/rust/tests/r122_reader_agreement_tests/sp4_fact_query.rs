// codechi:test rit
//! Liveness: the fact query's gates on the fact's own state, its source's state and the
//! visible successors. One behaviour's tests, kept together under 300 lines: splitting
//! them would separate the fact-query fixture from the tests that share it.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use locus_kit::adjectives::State;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceScope;
use locus_kit::fact_query::FactSourceState;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::*;

// --- Fact query, the fact's own state and its source's state -----------------

/// The fact query the liveness fact-query checks run. No sensitivity ceiling, so only
/// the state gates decide what is returned. The predicate and catalog match the
/// fact-ceiling fixture.
fn sp4_fact_query(source_states: BTreeSet<FactSourceState>) -> FactQuery {
    FactQuery {
        text_query: None,
        max_fact_sensitivity: None,
        exportable_facts_only: false,
        object: None,
        predicate: None,
        template_mask: None,
        review_state: None,
        event_after: None,
        event_before: None,
        catalog_id: CATALOG.into(),
        shape_id: None,
        predicate_ids: vec![SP4_PREDICATE.into()],
        subject: None,
        scope: FactSourceScope::Estate,
        source_states,
        assertion_kinds: BTreeSet::from(["asserted".to_string()]),
        polarities: BTreeSet::from(["positive".to_string()]),
        modalities: BTreeSet::from(["factual".to_string()]),
        limit: 100,
        cursor: None,
    }
}

/// Stores the canonical value the fact query reads for `fact`. Mirrors the fact-ceiling fixture.
fn sp4_store_canonical(storage: &dyn Storage, fact: &KGFact, label: &str) {
    let value = KGFactCanonicalValue {
        template_payload: None,
        source_attribution_proof: None,
        catalog_id: CATALOG.into(),
        catalog_digest: CATALOG_DIGEST.into(),
        shape_id: "sp4-shape".into(),
        predicate_id: SP4_PREDICATE.into(),
        value_type: "text".into(),
        normalized_value: format!("value {label}"),
        temporal_precision: None,
        assertion_kind: fact.assertion_kind(),
        polarity: "positive".into(),
        modality: "factual".into(),
        attribution: None,
        payload_version: 1,
    };
    FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &value).expect("insert canonical value");
}

/// The fact query, the fact's own state. Every fact sits on one Cluster-A source, one fact
/// per state raw. Only a fact in Cluster A is living, so only raws 0 to 3 may be
/// returned.
#[test]
fn sp4_v2_fact_query_admits_only_cluster_a_fact_state() {
    let (_store, estate, storage) = in_memory_estate("sp4-v2-fact");
    let content = "sp4 v2 fact-state source";
    let source = sp4_capture(&estate, content, NOW);
    let mut seeded = BTreeMap::new();
    for raw in RAW_RANGE {
        let label = format!("v2-state-{raw}");
        let fact = sp4_add_fact(&estate, storage.as_ref(), &source.id, content, &label, raw);
        sp4_store_canonical(storage.as_ref(), &fact, &label);
        seeded.insert(fact.id, raw);
    }
    let page = estate
        .query_facts(&sp4_fact_query(BTreeSet::from([FactSourceState::Current])), None)
        .expect("fact query");
    let ids: Vec<String> = page.facts.iter().map(|r| r.fact.id.clone()).collect();
    if let Some(mismatch) =
        admitted_mismatch("fact query, fact's own state", &sp4_raws(&seeded, &ids), &SP4_LIVING_RAWS)
    {
        panic!("{mismatch}");
    }
}

/// The fact query, the source's state. One source drawer per state raw, one fact on each,
/// and the fact itself at state 0. A source is Current when it is in Cluster A and
/// Superseded when it is raw 16. A source in any other state supports neither, so
/// its facts are returned under neither.
#[test]
fn sp4_v2_fact_query_admits_only_source_states_current_and_superseded() {
    let (_store, estate, storage) = in_memory_estate("sp4-v2-source");
    let mut source_raw = BTreeMap::new();
    for raw in RAW_RANGE {
        let content = format!("sp4 v2 source raw {raw}");
        let source = sp4_capture(&estate, &content, NOW + raw);
        write_bitmap(storage.as_ref(), "drawers", &source.id, "adjectiveBitmap", raw);
        let stored = stored_bitmap(storage.as_ref(), "drawers", &source.id, "adjectiveBitmap") & 63;
        assert_eq!(stored, raw, "fixture stores state raw {raw} on source {}", source.id);
        let label = format!("v2-source-{raw}");
        let fact = sp4_add_fact(&estate, storage.as_ref(), &source.id, &content, &label, 0);
        sp4_store_canonical(storage.as_ref(), &fact, &label);
        source_raw.insert(fact.id, raw);
    }
    let current = estate
        .query_facts(&sp4_fact_query(BTreeSet::from([FactSourceState::Current])), None)
        .expect("fact query, source Current");
    let current_ids: Vec<String> = current.facts.iter().map(|r| r.fact.id.clone()).collect();
    let superseded = estate
        .query_facts(&sp4_fact_query(BTreeSet::from([FactSourceState::Superseded])), None)
        .expect("fact query, source Superseded");
    let superseded_ids: Vec<String> = superseded.facts.iter().map(|r| r.fact.id.clone()).collect();
    let mut mismatches = Vec::new();
    mismatches.extend(admitted_mismatch(
        "fact query, source Current",
        &sp4_raws(&source_raw, &current_ids),
        &SP4_LIVING_RAWS,
    ));
    mismatches.extend(admitted_mismatch(
        "fact query, source Superseded",
        &sp4_raws(&source_raw, &superseded_ids),
        &[State::Superseded.raw_value()],
    ));
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// Overwrites one drawer row's lineage, the column the fact query's successor scan
/// matches a source on. The fixture writes past the store's write seam, as
/// `write_bitmap` does.
fn write_lineage(storage: &dyn Storage, id: &str, lineage_id: &str) {
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([("lineageID".to_string(), TypedValue::Text(lineage_id.to_string()))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update drawer lineage");
}

/// The fact query, the visible successors. The source is Current, and every successor
/// shares its lineage and is filed after it. A successor is visible when it is
/// Cluster A or raw 16 (Superseded). The undeclared raws 4 to 15 are not, so no
/// successor at those raws may be listed.
#[test]
fn sp4_v2_visible_successors_admit_cluster_a_and_superseded_only() {
    let (_store, estate, storage) = in_memory_estate("sp4-v2-successor");
    let content = "sp4 v2 successor source";
    let source = sp4_capture(&estate, content, NOW);
    let fact = sp4_add_fact(&estate, storage.as_ref(), &source.id, content, "v2-successor-source", 0);
    sp4_store_canonical(storage.as_ref(), &fact, "v2-successor-source");
    let mut successor_raw = BTreeMap::new();
    for raw in RAW_RANGE {
        let successor_content = format!("sp4 v2 successor raw {raw}");
        let successor = sp4_capture(&estate, &successor_content, NOW + 1_000 + raw);
        write_lineage(storage.as_ref(), &successor.id, &source.lineage_id.to_string());
        write_bitmap(storage.as_ref(), "drawers", &successor.id, "adjectiveBitmap", raw);
        successor_raw.insert(successor.id, raw);
    }
    let page = estate
        .query_facts(&sp4_fact_query(BTreeSet::from([FactSourceState::Current])), None)
        .expect("fact query, visible successors");
    let record = page
        .facts
        .iter()
        .find(|r| r.fact.id == fact.id)
        .expect("the source's fact is returned");
    if let Some(mismatch) = admitted_mismatch(
        "fact query, visible successors",
        &sp4_raws(&successor_raw, &record.source.visible_successor_ids),
        &[0, 1, 2, 3, State::Superseded.raw_value()],
    ) {
        panic!("{mismatch}");
    }
}
