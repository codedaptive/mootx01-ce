// codechi:test rit
//! Swift twins: `testExtractorPassesSelectorSpanBudgetToSplit`, `testDefaultSelectorSpanBudgetIs510`.
use fact_extraction_kit::*;
use fact_extraction_kit_providers::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use std::sync::{Arc, Mutex};

struct BudgetSelector(Arc<Mutex<Vec<usize>>>);
impl FactTemplateSelector for BudgetSelector {
    fn span_budget(&self) -> usize { 300 }
    fn split(&self, text: &str, budget: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        self.0.lock().unwrap().push(budget);
        Ok(vec![FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find_passes(&self) -> usize { 1 }
    fn find_pass(&self, _: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError> {
        Ok(FactSelectorPass::Lists(vec![vec![]; spans.len()]))
    }
    fn route(&self, _: &[String], _: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError> {
        Ok(vec![])
    }
}

struct DefaultSelector;
impl FactSpanListSelector for DefaultSelector {
    fn split(&self, _: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> { Ok(vec![]) }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> { Ok(vec![]) }
}

#[test]
fn default_selector_span_budget_is_510() {
    let selector: &dyn FactTemplateSelector = &DefaultSelector;
    assert_eq!(selector.span_budget(), 510);
}

#[test]
fn extractor_passes_selector_span_budget_to_split() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let library = FactTemplateLibrary::new(vec![serde_json::from_str(r#"{"schema_version":2,"template":"birthday","parent":"Demographics","shape":"factoid","bit":2,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["date_as_written"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"birthday_on","object":"value"}]}}"#).unwrap()], "test-library".into()).unwrap();
    let spec = FactExtractorModelSpec { provider_id: "test".into(), model_id: "tiny".into(), model_version: "1".into(),
        schema_version: "1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 10000, maximum_facts_per_source: 8 };
    let provider = SelectedTinyFactExtractor::new(spec, None, library, Arc::new(BudgetSelector(recorded.clone())),
        Arc::new(|_, _| panic!("empty selection must not generate")));
    let text = "Jane's birthday is next week.";
    let request = ShapedFactRequest::new(FactExtractionRequest { source_id: "source".into(), source_digest: "digest".into(),
        source_text: text.into(), eligible_source_spans: vec![FactSourceSpan { start: 0, end: text.chars().count(),
            start_utf8_byte: 0, end_utf8_byte: text.len() }], maximum_facts: 8 },
        FactSourceRevision { estate_id: "estate".into(), source_id: "source".into(), content_digest: "digest".into(), context_revision: String::new() },
        vec![], FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 8, maximum_facts: 8, deadline_unix_milliseconds: None });
    provider.extract_shaped(&request).unwrap();
    assert_eq!(*recorded.lock().unwrap(), [300]);
}
