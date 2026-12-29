//! The P11 seeded estate (from the shared `p11_canonical_facts.json`), the digest and the query builder.

use std::collections::BTreeSet;
use std::collections::HashMap;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceScope;
use locus_kit::fact_query::FactSourceState;
use locus_kit::frames::CaptureFrame;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::kg_fact::KGFact;
use locus_kit::kg_fact_operational::KGAssertionKind;
use serde::Deserialize;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_800_000_000_000;
pub(super) const CATALOG: &str = "fact-shapes-development-v1";
pub(super) const CATALOG_DIGEST: &str = "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec";

#[derive(Deserialize)]
struct Fixture { entries: Vec<Entry> }
#[derive(Deserialize)]
struct Candidate { subject: String, predicate: String, object: String,
    #[serde(rename = "evidenceQuote")] evidence_quote: String, #[serde(rename = "assertionKind")] assertion_kind: String }
#[derive(Deserialize)]
struct Entry { key: String, candidate: Candidate, polarity: String, modality: String,
    attribution: Option<String>, outcome: String, #[serde(rename = "normalizedValue")] normalized_value: Option<String>,
    precision: Option<String>, #[serde(rename = "shapeID")] shape_id: Option<String> }

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../../../../FactExtractionKit/Tests/Conformance/p11_canonical_facts.json"))
        .expect("shared P11 canonical fact fixture")
}

pub(super) struct Seeded { pub(super) estate: Estate, pub(super) sources: HashMap<String, String>, pub(super) store: Arc<InMemoryDrawerStore> }

pub(super) fn seeded() -> Seeded {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("drawer store"));
    let storage = store.storage().expect("source storage");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p11-fact-query"), None).expect("estate");
    let fixture = fixture();
    let mut ordered: Vec<_> = fixture.entries.into_iter().filter(|e| e.outcome == "accepted").collect();
    ordered.sort_by_key(|entry| (entry.key != "work-superseded", entry.key.clone()));
    let mut sources = HashMap::new();
    let work_lineage = Uuid::parse_str("11000000-0000-4000-8000-000000000001").unwrap();
    let mut facts = Vec::new();
    for (index, entry) in ordered.iter().enumerate() {
        let mut frame = CaptureFrame::new(&entry.candidate.evidence_quote, CaptureChannel::Typed,
            &format!("p11-{}", entry.key), LatticeAnchor::udc("004"), "p11-fixture", "p11-test");
        if entry.key.starts_with("work-") { frame.lineage_id = Some(work_lineage); }
        frame.sensitivity = if entry.key == "work-current" { AdjectiveSensitivity::Elevated } else { AdjectiveSensitivity::Normal };
        let drawer = estate.capture(frame, NOW + index as i64).expect("capture fixture source");
        sources.insert(entry.key.clone(), drawer.id.clone());

        let source = drawer.content.as_str();
        let mut fact = KGFact::new(format!("p11-{}", entry.key), entry.candidate.subject.clone(),
            entry.candidate.predicate.clone(), entry.candidate.object.clone(), drawer.id.clone(), NOW + index as i64);
        fact.added_by = "p11-fixture".into();
        fact.evidence_quote = entry.candidate.evidence_quote.clone();
        fact.evidence_start = 0;
        fact.evidence_end = source.chars().count() as i64;
        fact.evidence_start_utf8_byte = 0;
        fact.evidence_end_utf8_byte = source.len() as i64;
        fact.source_digest = digest(source);
        fact.extractor_provider_id = "fixture".into();
        fact.extractor_model_id = "fixture".into();
        fact.extractor_model_version = "1".into();
        fact.extraction_schema_version = "p11-v1".into();
        if entry.candidate.assertion_kind == "hypothesized" { fact.operational_bitmap = 2 << 4; }
        facts.push((fact, entry));
    }
    for (fact, entry) in facts {
        estate.add_kg_fact(&fact).expect("insert KGFact");
        let value = KGFactCanonicalValue { template_payload: None, source_attribution_proof: None,
            catalog_id: CATALOG.into(), catalog_digest: CATALOG_DIGEST.into(),
            shape_id: entry.shape_id.clone().unwrap(), predicate_id: entry.candidate.predicate.clone(),
            value_type: if entry.candidate.predicate == "birthday_on" { "date" } else { "text" }.into(),
            normalized_value: entry.normalized_value.clone().unwrap(), temporal_precision: entry.precision.clone(),
            assertion_kind: fact.assertion_kind(), polarity: entry.polarity.clone(),
            modality: entry.modality.clone(), attribution: entry.attribution.clone(), payload_version: 1,
        };
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &value)
            .expect("insert canonical value");
        if entry.key.starts_with("work-") {
            let role = if entry.key == "work-current" { "designer" } else { "researcher" };
            let source_id = &sources[&entry.key];
            let source = store.get_drawer(source_id).unwrap().unwrap();
            let mut role_fact = KGFact::new(format!("p11-{}-role", entry.key), "Jacke".into(),
                "has_role".into(), role.into(), source_id.clone(), NOW);
            role_fact.added_by = "p11-fixture".into();
            role_fact.evidence_quote = source.content.clone();
            role_fact.evidence_start = 0;
            role_fact.evidence_end = source.content.chars().count() as i64;
            role_fact.evidence_start_utf8_byte = 0;
            role_fact.evidence_end_utf8_byte = source.content.len() as i64;
            role_fact.source_digest = digest(&source.content);
            role_fact.extractor_provider_id = "fixture".into();
            role_fact.extractor_model_id = "fixture".into();
            role_fact.extractor_model_version = "1".into();
            role_fact.extraction_schema_version = "p11-v1".into();
            estate.add_kg_fact(&role_fact).expect("insert role KGFact");
            let role_value = KGFactCanonicalValue { template_payload: None, source_attribution_proof: None, catalog_id: CATALOG.into(), catalog_digest: CATALOG_DIGEST.into(),
                shape_id: "work".into(), predicate_id: "has_role".into(), value_type: "text".into(),
                normalized_value: role.into(), temporal_precision: None, assertion_kind: KGAssertionKind::Asserted,
                polarity: "positive".into(), modality: "factual".into(), attribution: None, payload_version: 1 };
            FactCanonicalValueStore::insert(storage.row_store().as_ref(), &role_fact.id, &role_value)
                .expect("insert role canonical value");
        }
    }
    Seeded { estate, sources, store }
}

pub(super) fn digest(text: &str) -> String {
    substrate_kernel::sha256::hash(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn make_query(predicates: &[&str], shape: Option<&str>, states: &[FactSourceState],
    assertion_kinds: &[&str], polarities: &[&str], modalities: &[&str], limit: usize) -> FactQuery {
    FactQuery { text_query: None, max_fact_sensitivity: None, exportable_facts_only: false, object: None, predicate: None, template_mask: None, review_state: None, event_after: None, event_before: None, catalog_id: CATALOG.into(), shape_id: shape.map(str::to_owned),
        predicate_ids: predicates.iter().map(|s| (*s).to_owned()).collect(), subject: None,
        scope: FactSourceScope::Estate, source_states: states.iter().copied().collect::<BTreeSet<_>>(),
        assertion_kinds: assertion_kinds.iter().map(|s| (*s).to_owned()).collect(),
        polarities: polarities.iter().map(|s| (*s).to_owned()).collect(),
        modalities: modalities.iter().map(|s| (*s).to_owned()).collect(), limit, cursor: None }
}
