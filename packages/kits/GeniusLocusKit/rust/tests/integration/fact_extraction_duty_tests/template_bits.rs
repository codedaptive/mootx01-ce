use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use locus_kit::drawer_store::DrawerStore;

use super::support::{capture, open, spec, FakeExtractor, NOW};

/// An extractor that fills a template library (ADR-037) and extracts like `FakeExtractor`.
struct TemplatedExtractor { inner: FakeExtractor, library: Option<fact_extraction_kit::FactTemplateLibrary> }
impl FactExtractor for TemplatedExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { self.inner.spec() }
    fn template_library(&self) -> Option<&fact_extraction_kit::FactTemplateLibrary> { self.library.as_ref() }
    fn extract(&self, r: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> { self.inner.extract(r) }
}

fn template_library(bits: &[(&str, i64)], digest: &str) -> fact_extraction_kit::FactTemplateLibrary {
    fact_extraction_kit::FactTemplateLibrary::new(bits.iter().map(|(template, bit)| serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": template, "parent": "Test", "shape": "factoid", "bit": bit,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "slot_map": {}, "fixed": {}, "extras": [],
        "projection": {"subject": ["subject"], "predicates": [{"predicate": "other_fact", "object": "value"}]}
    })).unwrap()).collect(), digest.into()).unwrap()
}

fn templated(bits: &[(&str, i64)], digest: &str) -> Arc<dyn FactExtractor> {
    Arc::new(TemplatedExtractor { inner: FakeExtractor { spec: spec(), empty: true, grounded: true },
        library: Some(template_library(bits, digest)) })
}

fn recorded(pairs: &[(&str, i64)]) -> std::collections::BTreeMap<String, i64> {
    pairs.iter().map(|(t, b)| (t.to_string(), *b)).collect()
}

#[test]
fn template_bits_are_checked_and_recorded_at_activation() {
    use genius_locus_kit::GeniusLocusKitError;
    use locus_kit::fact_extractor_model_store::FactExtractorModelStore;
    let (mut coordinator, handle, store) = open();
    let registry = FactExtractorModelStore::new(store.storage().unwrap());
    coordinator.activate_fact_extractor(templated(&[("age", 0), ("birthday", 2)], "lib-a"), "templated-a", &handle).unwrap();
    assert_eq!(registry.recorded_template_bits().unwrap(), recorded(&[("age", 0), ("birthday", 2)]));
    let active = registry.active().unwrap();
    // A library that moves a recorded template is refused before any write.
    assert_eq!(
        coordinator.activate_fact_extractor(templated(&[("age", 0), ("birthday", 5)], "lib-b"), "templated-b", &handle).unwrap_err(),
        GeniusLocusKitError::TemplateLibraryRefused(fact_extraction_kit::FactTemplateLibraryError::ReassignedBit {
            template: "birthday".into(), recorded_bit: 2, library_bit: 5 }));
    assert_eq!(registry.active().unwrap(), active);
    assert_eq!(registry.all().unwrap().len(), 1);
    // A library that keeps every recorded bit and adds one on a free bit activates and extends the record.
    coordinator.activate_fact_extractor(templated(&[("age", 0), ("birthday", 2), ("health", 29)], "lib-c"), "templated-c", &handle).unwrap();
    assert_eq!(registry.recorded_template_bits().unwrap(), recorded(&[("age", 0), ("birthday", 2), ("health", 29)]));
    // An extractor without a template library records nothing and is never refused.
    coordinator.activate_fact_extractor(Arc::new(TemplatedExtractor { inner: FakeExtractor { spec: spec(), empty: true, grounded: true }, library: None }),
        "plain", &handle).unwrap();
    assert_eq!(registry.recorded_template_bits().unwrap(), recorded(&[("age", 0), ("birthday", 2), ("health", 29)]));
}

/// Always lists every template of the library it is built for.
struct AllTemplates(Vec<String>);
impl fact_extraction_kit::FactSpanListSelector for AllTemplates {
    fn split(&self, text: &str, _: usize) -> Result<Vec<fact_extraction_kit::FactTemplateSourceSpan>, FactExtractionError> {
        Ok(vec![fact_extraction_kit::FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<fact_extraction_kit::FactTemplateFinding>, FactExtractionError> {
        Ok(fact_extraction_kit::ordered_findings(self.0.iter()
            .map(|t| fact_extraction_kit::FactTemplateFinding { template: t.clone(), variant: None, confidence: 1.0 }).collect()))
    }
}

/// End to end (ADR-037): a selected-template extraction stores its fact with
/// the template's bit in `template_bitmap`, and the fact query filters on it.
#[test]
fn a_template_extraction_stores_the_template_bit_and_the_query_filters_on_it() {
    use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState};
    use std::collections::BTreeSet;
    let (mut coordinator, handle, store) = open();
    let text = "Jane is an engineer at Acme.";
    let source = capture(&coordinator, &handle, text);
    let library = fact_extraction_kit::FactTemplateLibrary::new(vec![serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "fixed": {}, "extras": [],
        "slot_map": {"subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]},
        "projection": {"subject": ["subject"], "predicates": [
            {"predicate": "works_at", "object": "qualifier"}, {"predicate": "has_role", "object": "value"}]}
    })).unwrap()], "e2e-library".into()).unwrap();
    let mut model = spec();
    model.maximum_input_characters = 1_000_000;
    let extractor = fact_extraction_kit_providers::SelectedTinyFactExtractor::new(model, None, library,
        Arc::new(AllTemplates(vec!["occupation".into()])),
        Arc::new(|_: &str, _: &fact_extraction_kit::FactWorkBudget|
            Ok(r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#.to_string())));
    coordinator.activate_fact_extractor(Arc::new(extractor), "template-e2e", &handle).unwrap();
    let mut filed = 0;
    for index in 0..16 {
        filed += coordinator.run_fact_extraction_batch(&handle, 16, NOW + index * 1000).unwrap().facts_filed;
        if filed > 0 { break; }
    }
    let facts = store.all_kg_facts().unwrap();
    let fact = facts.iter().find(|f| f.source_drawer_id == source && f.predicate == "works_at").expect("template fact stored");
    assert_eq!(fact.template_bitmap, 1 << 9);
    assert_eq!(fact.template_bits(), vec![9]);
    let query = |mask: i64| FactQuery { catalog_id: fact_extraction_kit::FactShapeCatalog::CATALOG_ID.into(), shape_id: None,
        predicate_ids: vec!["works_at".into()], subject: None, text_query: None, max_fact_sensitivity: None,
        exportable_facts_only: false, template_mask: Some(mask), review_state: None, event_after: None, event_before: None, object: None, predicate: None,
        scope: FactSourceScope::SourceIDs(vec![source.clone()]), source_states: BTreeSet::from([FactSourceState::Current]),
        assertion_kinds: BTreeSet::from(["asserted".into()]), polarities: BTreeSet::from(["positive".into()]),
        modalities: BTreeSet::from(["factual".into(), "quoted".into()]), limit: 10, cursor: None };
    let page = coordinator.query_facts(&handle, &query(1 << 9), None).unwrap();
    assert_eq!(page.facts.iter().map(|r| r.fact.id.clone()).collect::<Vec<_>>(), vec![fact.id.clone()]);
    assert!(coordinator.query_facts(&handle, &query(1 << 2), None).unwrap().facts.is_empty());
}

/// A retired template's bit stays reserved when the same recipe is re-activated
/// with a library that dropped it (ADR-037 §2). Twin of the Swift test.
#[test]
fn a_retired_template_bit_stays_reserved_across_reactivation() {
    let (mut coordinator, handle, _store) = open();
    coordinator.activate_fact_extractor(templated(&[("x", 5)], "lib-1"), "same-recipe", &handle).unwrap();
    coordinator.activate_fact_extractor(templated(&[("z", 6)], "lib-2"), "same-recipe", &handle).unwrap();
    assert_eq!(
        coordinator.activate_fact_extractor(templated(&[("y", 5)], "lib-3"), "same-recipe", &handle).unwrap_err(),
        genius_locus_kit::GeniusLocusKitError::TemplateLibraryRefused(
            fact_extraction_kit::FactTemplateLibraryError::BitHeldByAnotherTemplate {
                bit: 5, recorded_template: "x".into(), library_template: "y".into() }));
}
