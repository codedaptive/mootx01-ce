// codechi:test rit
//! Contract 2.0.0 C5 v2, the fixed no-model parser check: each case of
//! `Tests/Conformance/fact_parser_v2.json` is one finder-list entry run through
//! `SelectedTinyFactExtractor` with a stub selector and a stub generator; each
//! stored candidate (v4 fields, evidence quote, projected triple) and the
//! refusal reasons must match the file, which the Swift
//! port wrote (Swift is ground truth). The Swift twin is
//! `FactParserV2ConformanceTests`.
use fact_extraction_kit::*;
use fact_extraction_kit_providers::SelectedTinyFactExtractor;
use serde_json::Value;
use std::{path::Path, sync::Arc};

/// One span holding the whole text, routed to `0` alone.
struct OneEntry(String);
impl FactSpanListSelector for OneEntry {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        Ok(vec![FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        Ok(vec![FactTemplateFinding { template: self.0.clone(), variant: None, confidence: 1.0 }])
    }
}

#[test]
fn every_case_matches_the_vector() {
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance");
    let vector: Value = serde_json::from_slice(&std::fs::read(conformance.join("fact_parser_v2.json")).unwrap()).unwrap();
    let library = library();
    let cases = vector["cases"].as_array().unwrap();
    assert!(cases.len() > 400);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let result = run(&library, case["template"].as_str().unwrap(), case["text"].as_str().unwrap(), case["raw"].as_str().unwrap());
        let accepted: Vec<Value> = result
            .canonical_candidates
            .iter()
            .map(|c| {
                serde_json::json!({
                    "fields": c.canonical_value.template_payload.as_ref().unwrap().fields,
                    "evidence": c.candidate.evidence_quote,
                    "subject": c.candidate.subject,
                    "predicate": c.candidate.predicate,
                    "object": c.candidate.object,
                })
            })
            .collect();
        let expected: Vec<Value> = serde_json::from_value(case["accepted"].clone()).unwrap();
        let reasons: Vec<String> = serde_json::from_value(case["reasons"].clone()).unwrap();
        assert_eq!(accepted, expected, "{name}");
        assert_eq!(result.rejected_reasons, reasons, "{name}");
    }
}

/// One list entry for `template` on a span holding the whole `text`, with
/// `raw` as the generation, through `SelectedTinyFactExtractor`.
fn run(library: &FactTemplateLibrary, template: &str, text: &str, raw: &str) -> ShapedFactResult {
    let raw = raw.to_string();
    let extractor = SelectedTinyFactExtractor::new(
        FactExtractorModelSpec {
            provider_id: "test".into(),
            model_id: "tiny".into(),
            model_version: "1".into(),
            schema_version: "1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 100_000,
            maximum_facts_per_source: 64,
        },
        None,
        library.clone(),
        Arc::new(OneEntry(template.into())),
        Arc::new(move |_: &str, _: &FactWorkBudget| Ok(raw.clone())),
    );
    let request = ShapedFactRequest::new(
        FactExtractionRequest {
            source_id: "s".into(),
            source_digest: "d".into(),
            source_text: text.into(),
            eligible_source_spans: vec![FactSourceSpan {
                start: 0,
                end: text.chars().count(),
                start_utf8_byte: 0,
                end_utf8_byte: text.len(),
            }],
            maximum_facts: 64,
        },
        FactSourceRevision {
            estate_id: "e".into(),
            source_id: "s".into(),
            content_digest: "d".into(),
            context_revision: String::new(),
        },
        vec![],
        FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 8, maximum_facts: 64, deadline_unix_milliseconds: None },
    );
    extractor.extract_shaped(&request).unwrap()
}

fn library() -> FactTemplateLibrary {
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance");
    let vector: Value = serde_json::from_slice(&std::fs::read(conformance.join("fact_parser_v2.json")).unwrap()).unwrap();
    FactTemplateLibrary::load(&conformance.join(vector["templates_directory"].as_str().unwrap()), "fact-parser-v2".into()).unwrap()
}

/// Control characters, bidi controls and joiners glue text; they do not
/// separate words. A value whose match touches one does not ground, and an
/// evidence interval holding a control or bidi control is refused, so the
/// adversarial texts (cases 8, 9 and 10) store nothing. A
/// joiner inside an emoji between two words changes nothing. The Swift twin
/// is `controlsAndJoinersDoNotSeparateWords`, on the same strings.
#[test]
fn controls_and_joiners_do_not_separate_words() {
    let library = library();
    let raw = |subject: &str, value: &str| {
        serde_json::json!({"characteristic": [{"Subject": subject, "Value": value, "Qualifier": ""}]}).to_string()
    };
    let reasons = |text: &str, subject: &str, value: &str| run(&library, "characteristic", text, &raw(subject, value)).rejected_reasons;
    assert_eq!(reasons("status\u{0} code bell red", "status", "code"), ["characteristic:ungrounded"]);
    assert_eq!(reasons("\u{202E}abc\u{202C} is \u{2067}\u{645}\u{631}\u{62D}\u{628}\u{627}\u{2069}", "abc", "\u{645}\u{631}\u{62D}\u{628}\u{627}"),
               ["characteristic:ungrounded"]);
    assert_eq!(reasons("family\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}gathering today", "family", "gathering"),
               ["characteristic:ungrounded"]);
    // A value that carries the joiner itself does not ground either.
    assert_eq!(reasons("family\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}gathering today", "family", "\u{200D}gathering"),
               ["characteristic:ungrounded"]);
    assert_eq!(reasons("family\u{200D}\u{1F468} gathering today", "family\u{200D}", "gathering"), ["characteristic:ungrounded"]);
    assert_eq!(reasons("bell \u{1B}[31m red end", "bell", "red"), ["characteristic:control_in_evidence"]);
    let kept = run(&library, "characteristic", "my family \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} gathering today",
                   &raw("family", "gathering"));
    assert_eq!(kept.rejected_reasons, Vec::<String>::new());
    assert_eq!(kept.canonical_candidates[0].candidate.evidence_quote, "family \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467} gathering");
}
