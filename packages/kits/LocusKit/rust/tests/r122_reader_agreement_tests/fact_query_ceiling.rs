// codechi:test rit
//! LOCUSKIT_SPEC § B-8c: the fact query's `max_fact_sensitivity` ceiling refuses undeclared sensitivity raws.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceScope;
use locus_kit::fact_query::FactSourceState;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::*;

// --- The fact query's sensitivity ceiling -----------------------------------

/// Overwrites the adjective bitmap of a stored `kg_facts` row, bypassing the write
/// seam. This is the raw row write `write_adjective_bitmap` makes for drawers.
fn write_kg_fact_bitmap(storage: &dyn Storage, id: &str, bitmap: i64) {
    storage
        .row_store()
        .update(
            "kg_facts",
            BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(bitmap))]),
            &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update kg_facts adjectiveBitmap");
}

/// One source drawer and one fact per sensitivity raw 0..=63. Each fact and each
/// source has state raw 0, so the state gate passes and the sensitivity ceiling
/// is the only thing under test. The query asks for ceiling Elevated (16), and
/// the ruling admits the facts whose sensitivity raw is 0 or 16.
#[test]
fn v4_fact_query_sensitivity_ceiling_refuses_undeclared_raws() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("drawer store"));
    let storage = store.storage().expect("storage");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("r122-fact"), None)
        .expect("estate");
    let predicate = "r122_sensitivity";
    let mut seeded: BTreeMap<String, i64> = BTreeMap::new();
    for raw in RAW_RANGE {
        let content = format!("r122 fact source raw {raw}");
        let source = estate
            .capture(
                CaptureFrame::new(&content, CaptureChannel::Typed, "r122-fact", LatticeAnchor::udc("004"), "r122-fixture", "r122-test"),
                NOW + raw,
            )
            .expect("capture source");
        let mut fact = KGFact::new(
            format!("r122-fact-{raw}"),
            format!("subject {raw}"),
            predicate.into(),
            format!("object {raw}"),
            source.id.clone(),
            NOW + raw,
        );
        fact.added_by = "r122-fixture".into();
        fact.evidence_quote = content.clone();
        fact.evidence_start = 0;
        fact.evidence_end = content.chars().count() as i64;
        fact.evidence_start_utf8_byte = 0;
        fact.evidence_end_utf8_byte = content.len() as i64;
        fact.source_digest = digest(&content);
        fact.extractor_provider_id = "fixture".into();
        fact.extractor_model_id = "fixture".into();
        fact.extractor_model_version = "1".into();
        fact.extraction_schema_version = "r122-v1".into();
        // The write seam refuses an undeclared sensitivity raw: `add_kg_fact` calls
        // `unfileable_access`. So the fact is filed at a declared bitmap (all
        // fields 0), and the sensitivity raw is then written under the seam, as a
        // corrupt or foreign row would arrive. The query path reads that row.
        fact.adjective_bitmap = 0;
        estate.add_kg_fact(&fact).expect("insert KGFact");
        write_kg_fact_bitmap(storage.as_ref(), &fact.id, raw << 6);
        let value = KGFactCanonicalValue {
            template_payload: None,
            source_attribution_proof: None,
            catalog_id: CATALOG.into(),
            catalog_digest: CATALOG_DIGEST.into(),
            shape_id: "r122-shape".into(),
            predicate_id: predicate.into(),
            value_type: "text".into(),
            normalized_value: format!("value {raw}"),
            temporal_precision: None,
            assertion_kind: fact.assertion_kind(),
            polarity: "positive".into(),
            modality: "factual".into(),
            attribution: None,
            payload_version: 1,
        };
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &value).expect("insert canonical value");
        seeded.insert(fact.id.clone(), raw);
    }

    let query = FactQuery {
        text_query: None,
        max_fact_sensitivity: Some(AdjectiveSensitivity::Elevated.raw_value()),
        exportable_facts_only: false,
        object: None,
        predicate: None,
        template_mask: None,
        review_state: None,
        event_after: None,
        event_before: None,
        catalog_id: CATALOG.into(),
        shape_id: None,
        predicate_ids: vec![predicate.into()],
        subject: None,
        scope: FactSourceScope::Estate,
        source_states: BTreeSet::from([FactSourceState::Current]),
        assertion_kinds: BTreeSet::from(["asserted".to_string()]),
        polarities: BTreeSet::from(["positive".to_string()]),
        modalities: BTreeSet::from(["factual".to_string()]),
        limit: 100,
        cursor: None,
    };
    let page = estate.query_facts(&query, None).expect("fact query");

    let mut admitted = BTreeSet::new();
    for record in &page.facts {
        let raw = *seeded
            .get(&record.fact.id)
            .unwrap_or_else(|| panic!("fact query returned an unseeded fact {}", record.fact.id));
        // Guard: the stored sensitivity is the seeded raw, so the result is not
        // decided by a bitmap the fixture failed to write.
        assert_eq!((record.fact.adjective_bitmap >> 6) & 63, raw, "stored sensitivity of fact {}", record.fact.id);
        admitted.insert(raw);
    }
    if let Some(mismatch) = admitted_mismatch("fact query at ceiling 16", &admitted, &[0, 16]) {
        panic!("{mismatch}");
    }
}
