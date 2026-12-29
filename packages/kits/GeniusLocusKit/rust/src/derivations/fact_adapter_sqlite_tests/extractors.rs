//! Controlled fact extractors and span selectors the SQLite fact contract tests drive.

use super::*;
use super::test_support::*;

/// Fills one birthday fact per source and, on the target's n-th model call,
/// applies `changes[n]` to the target from inside that call: a change that
/// lands between inference and publication. Counts the target's model calls.
pub(super) struct RegradingExtractor {
    spec: FactExtractorModelSpec,
    coordinator: std::sync::Weak<std::sync::Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    target: String,
    changes: Vec<MutationKind>,
    pub(super) target_calls: std::sync::atomic::AtomicUsize,
}
impl RegradingExtractor {
    pub(super) fn new(coordinator: &std::sync::Arc<std::sync::Mutex<EstateCoordinator>>, handle: &EstateHandle, target: &str, changes: Vec<MutationKind>) -> Self {
        Self { spec: FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"untyped".into(),model_version:"1".into(),
                schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:16_384,maximum_facts_per_source:8},
            coordinator: std::sync::Arc::downgrade(coordinator), handle: *handle, target: target.into(), changes, target_calls: Default::default() }
    }
}
impl FactExtractor for RegradingExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        use std::sync::atomic::Ordering;
        if request.source_id == self.target {
            let call = self.target_calls.fetch_add(1, Ordering::SeqCst);
            if let Some(change) = self.changes.get(call) {
                let coordinator = self.coordinator.upgrade().expect("the test's coordinator outlives the batch");
                coordinator.lock().unwrap().mutate_at(&self.handle, &self.target, change.clone(), None, NOW).expect("change during inference");
            }
        }
        let (subject, object) = BIRTHDAYS.iter().find(|(text,_,_)| *text == request.source_text)
            .map(|(_,subject,object)| (*subject,*object)).unwrap_or(("",""));
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates: vec![FactCandidate { source_attribution_proof: None, subject: subject.into(), predicate: "birthday".into(),
                object: object.into(), evidence_quote: request.source_text.clone(), confidence: 0.97,
                assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] }] })
    }
}
pub(super) const BIRTHDAYS: [(&str,&str,&str);3] = [("Jack's birthday is June 20th.","Jack","June 20th"),
    ("Ann's birthday is May 2nd.","Ann","May 2nd"),("Bob's birthday is July 4th.","Bob","July 4th")];

/// Answers only the model window that holds the birthday, on its first
/// `answering` calls to that window (then with nothing); counts those calls.
pub(super) struct WindowExtractor { spec: FactExtractorModelSpec, pub(super) fact_calls: std::sync::atomic::AtomicUsize, answering: usize }
impl WindowExtractor {
    pub(super) fn new(answering: usize) -> Self {
        Self { spec: FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"windowed".into(),model_version:"1".into(),
            schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:700,maximum_facts_per_source:8},
            fact_calls: Default::default(), answering }
    }
}
impl FactExtractor for WindowExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let window = request.source_text.contains(BIRTHDAYS[0].0);
        let call = if window { self.fact_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 } else { 0 };
        let found = window && call <= self.answering;
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates: if found { vec![FactCandidate { source_attribution_proof: None, subject: "Jack".into(), predicate: "birthday".into(),
                object: "June 20th".into(), evidence_quote: BIRTHDAYS[0].0.into(), confidence: 0.97,
                assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] }] } else { vec![] } })
    }
}

/// A producer estate holding one two-window source (the fact in the first
/// window) and an activated `WindowExtractor`.
pub(super) fn two_window_source(root: &std::path::Path, recipe: &str, answering: usize)
    -> (EstateCoordinator, EstateHandle, Arc<SqliteDrawerStore>, String, std::sync::Arc<WindowExtractor>) {
    let (mut a,ah,astore,_storage)=peer(&root.join("producer.sqlite"));
    let source=format!("{} {}",BIRTHDAYS[0].0,"é😀 Background material. ".repeat(40));
    // Policy pins and inference windows read the source row, not SSC facts or the wing lexicon.
    let id=a.estate_for(&ah).unwrap().capture(CaptureFrame::new(&source,CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let extractor=std::sync::Arc::new(WindowExtractor::new(answering));
    a.activate_fact_extractor(extractor.clone(),recipe,&ah).unwrap();
    (a,ah,astore,id,extractor)
}

/// Answers the occupation template whenever the span holds "Acme".
pub(super) struct AllTemplates(Vec<String>);
impl fact_extraction_kit::FactSpanListSelector for AllTemplates {
    fn split(&self, text: &str, _: usize) -> Result<Vec<fact_extraction_kit::FactTemplateSourceSpan>, fact_extraction_kit::FactExtractionError> {
        Ok(vec![fact_extraction_kit::FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<fact_extraction_kit::FactTemplateFinding>, fact_extraction_kit::FactExtractionError> {
        Ok(fact_extraction_kit::ordered_findings(self.0.iter()
            .map(|t| fact_extraction_kit::FactTemplateFinding { template: t.clone(), variant: None, confidence: 1.0 }).collect()))
    }
}

/// The occupation template under library `digest`, over 700-character
/// windows, answering each prompt through `generate`.
pub(super) fn occupation_extractor(digest: &str,
    generate: impl Fn(&str, &fact_extraction_kit::FactWorkBudget) -> Result<String, FactExtractionError> + Send + Sync + 'static)
    -> std::sync::Arc<fact_extraction_kit_providers::SelectedTinyFactExtractor> {
    let library =fact_extraction_kit::FactTemplateLibrary::new(vec![serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "fixed": {}, "extras": [],
        "slot_map": {"subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]},
        "projection": {"subject": ["subject"], "predicates": [
            {"predicate": "works_at", "object": "qualifier"}, {"predicate": "has_role", "object": "value"}]}
    })).unwrap()], digest.into()).unwrap();
    let model = FactExtractorModelSpec { provider_id: "test-provider".into(), model_id: "nuextract-test".into(),
        model_version: "q8".into(), schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 700, maximum_facts_per_source: 8 };
    std::sync::Arc::new(fact_extraction_kit_providers::SelectedTinyFactExtractor::new(model, None, library,
        std::sync::Arc::new(AllTemplates(vec!["occupation".into()])), std::sync::Arc::new(generate)))
}
