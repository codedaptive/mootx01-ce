//! Fixtures and fakes shared by the `SelectedTinyFactExtractor` unit tests.
//! Over 150 lines: this is the one setup file the five test files beside it share (one support file per
//! test folder).
use fact_extraction_kit::*;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;

pub(super) fn library() -> FactTemplateLibrary {
    FactTemplateLibrary::new(vec![serde_json::from_str(r#"{"schema_version":2,"template":"birthday","parent":"Demographics","shape":"factoid","bit":2,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{"relative":{"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"]}},"slot_map":{"subject":["subject"],"value":["date_as_written"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"birthday_on","object":"value"}]}}"#).unwrap(),serde_json::from_str(r#"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#).unwrap()],"test-library".into()).unwrap()
}
pub(super) struct Selector(pub(super) bool);
impl FactSpanListSelector for Selector {
    fn split(
        &self,
        text: &str,
        _: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        Ok(vec![FactTemplateSourceSpan {
            text: text.into(),
            start_scalar: 0,
            end_scalar: text.chars().count(),
        }])
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        Ok(if self.0 {
            vec![
                FactTemplateFinding { template: "birthday".into(), variant: Some("relative".into()), confidence: 1.0 },
                FactTemplateFinding { template: "occupation".into(), variant: None, confidence: 0.75 },
            ]
        } else {
            vec![]
        })
    }
}
pub(super) fn spec() -> FactExtractorModelSpec {
    FactExtractorModelSpec {
        provider_id: "test".into(),
        model_id: "tiny".into(),
        model_version: "1".into(),
        schema_version: "1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 10000,
        maximum_facts_per_source: 8,
    }
}
pub(super) fn request() -> ShapedFactRequest {
    dated_request("Jane's birthday is next week. Jane is an engineer at Acme.")
}
pub(super) fn dated_request(text: &str) -> ShapedFactRequest {
    let mut r = ShapedFactRequest::new(
        FactExtractionRequest {
            source_id: "source".into(),
            source_digest: "digest".into(),
            source_text: text.into(),
            eligible_source_spans: vec![FactSourceSpan {
                start: 0,
                end: text.chars().count(),
                start_utf8_byte: 0,
                end_utf8_byte: text.len(),
            }],
            maximum_facts: 8,
        },
        FactSourceRevision {
            estate_id: "estate".into(),
            source_id: "source".into(),
            content_digest: "digest".into(),
            context_revision: String::new(),
        },
        vec![],
        FactWorkBudget {
            maximum_input_tokens: 6144,
            maximum_chunks: 8,
            maximum_facts: 8,
            deadline_unix_milliseconds: None,
        },
    );
    r.source_context = Some(r#"{"conversation_date":"2026-09-26","speaker":"user"}"#.into());
    r
}
/// A selector of two passes; the second field gives the scalar index the
/// split cuts at. Each pass logs the first four characters of the
/// record's first span, and the route sends one occupation entry on the
/// second span. Swift: `SelectedTinyRecordRoutingTests.TwoPassSelector`.
pub(super) struct TwoPass(pub(super) Arc<std::sync::Mutex<Vec<String>>>, pub(super) fn(&str) -> usize);
pub(super) fn before_jane(text: &str) -> usize {
    text[..text.find("Jane is").unwrap()].chars().count()
}
impl FactTemplateSelector for TwoPass {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        let chars: Vec<char> = text.chars().collect();
        let cut = (self.1)(text);
        Ok(vec![
            FactTemplateSourceSpan { text: chars[..cut].iter().collect(), start_scalar: 0, end_scalar: cut },
            FactTemplateSourceSpan { text: chars[cut..].iter().collect(), start_scalar: cut, end_scalar: chars.len() },
        ])
    }
    fn find_passes(&self) -> usize { 2 }
    fn find_pass(&self, pass: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError> {
        self.0.lock().unwrap().push(format!("pass{pass}:{}", spans[0].chars().take(4).collect::<String>()));
        Ok(FactSelectorPass::Probabilities(spans.iter().map(|_| BTreeMap::from([("occupation".to_string(), pass as f64)])).collect()))
    }
    fn route(&self, _: &[String], passes: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError> {
        if passes.len() != 2 {
            return Err(FactExtractionError::InvalidRequest("selector pass contract mismatch".into()));
        }
        Ok(vec![FactRoutedFinding {
            span: 1,
            finding: FactTemplateFinding { template: "occupation".into(), variant: None, confidence: 0.75 },
        }])
    }
}

pub(super) struct Listed(pub(super) Vec<FactTemplateFinding>);
impl FactSpanListSelector for Listed {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        FactSpanListSelector::split(&Selector(true), text, 510)
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        Ok(self.0.clone())
    }
}
/// Lists `birthday` only, with no variant, as the finders list it.
pub(super) struct TemplatesOnly;
impl FactSpanListSelector for TemplatesOnly {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        FactSpanListSelector::split(&Selector(true), text, 510)
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        Ok(vec![FactTemplateFinding { template: "birthday".into(), variant: None, confidence: 0.99 }])
    }
}
pub(super) fn alias_library() -> FactTemplateLibrary {
    let mut lib = library();
    let birthday = lib
        .templates
        .get_mut("birthday")
        .unwrap()
        .variants
        .get_mut("relative")
        .unwrap();
    birthday.model_list_alias = Some("Birthdays".into());
    birthday.model_field_aliases = [
        ("subject".into(), "Whose birthday".into()),
        (
            "value".into(),
            "When is the birthday relative to now".into(),
        ),
        ("qualifier".into(), "Birthday note".into()),
    ]
    .into();
    FactTemplateLibrary::new(lib.templates.into_values().collect(), "aliased-test".into())
        .unwrap()
}

/// purchase: a fact whose `action` is fixed to "bought" (contract 2.0.0 C1).
pub(super) fn purchase_library() -> FactTemplateLibrary {
    FactTemplateLibrary::new(vec![serde_json::from_str(r#"{"schema_version":2,"template":"purchase","parent":"Transactions","shape":"fact","bit":28,"fields":["actor","action","object","when","where","outcome","price"],"field_types":{"actor":"string","action":"string","object":"string","when":"string","where":"string","outcome":"string","price":"string"},"required_fields":["action"],"variants":{},"slot_map":{"actor":["buyer"],"object":["item"]},"fixed":{"action":"bought"},"extras":["price"],"projection":{"subject":["actor","object","action"],"predicates":[{"predicate":"purchased","object":"object"},{"predicate":"purchased","object":"action"}]}}"#).unwrap()], "purchase-library".into()).unwrap()
}
struct PurchaseSelector;
impl FactSpanListSelector for PurchaseSelector {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        FactSpanListSelector::split(&Selector(true), text, 510)
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        Ok(vec![FactTemplateFinding { template: "purchase".into(), variant: None, confidence: 1.0 }])
    }
}
pub(super) fn purchase_run(raw: &'static str, text: &str) -> ShapedFactResult {
    SelectedTinyFactExtractor::new(
        spec(),
        None,
        purchase_library(),
        Arc::new(PurchaseSelector),
        Arc::new(move |prompt: &str, _: &FactWorkBudget| {
            assert!(!prompt.contains("\"action\""));
            Ok(raw.into())
        }),
    )
    .extract_shaped(&dated_request(text))
    .unwrap()
}

/// Records every observation. Swift twin: `FactExtractionObserverTests.Recorder`.
#[derive(Default)]
pub(super) struct Recorder(pub(super) std::sync::Mutex<Vec<FactExtractionObservation>>);
impl FactExtractionObserver for Recorder {
    fn observe(&self, observation: &FactExtractionObservation) { self.0.lock().unwrap().push(observation.clone()); }
}
struct FixedJudge;
impl FactJudge for FixedJudge {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: 0.75 })
    }
}
pub(super) fn observed(recorder: Arc<Recorder>) -> SelectedTinyFactExtractor {
    SelectedTinyFactExtractor::new(spec(), None, library(), Arc::new(Selector(true)), Arc::new(|prompt, _| {
        Ok(if prompt.contains("\"birthday.relative\"") {
            r#"{"birthday.relative":[{"subject":"Jane","value":"next week","qualifier":""}]}"#
        } else {
            r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
        }.into())
    })).with_judge(Arc::new(FixedJudge), None).with_observer(recorder)
}
pub(super) fn calls(events: &[FactExtractionObservation]) -> Vec<(FactExtractionStage, f64)> {
    events.iter().filter_map(|e| match e {
        FactExtractionObservation::ModelCall { stage, seconds } => Some((*stage, *seconds)),
        _ => None,
    }).collect()
}
