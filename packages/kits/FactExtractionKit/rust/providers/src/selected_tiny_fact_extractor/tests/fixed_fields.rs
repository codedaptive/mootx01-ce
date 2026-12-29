// codechi:test rit
use super::support::*;
use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use fact_extraction_kit::*;
use std::collections::BTreeMap;

/// A fixed field is not in the prompt; the parser sets it after a row decodes, the required-field and
/// projection checks see it, grounding and evidence skip it, and an empty row stays empty. The Swift twin
/// is `testFixedFieldIsSetByTheParserAndExemptFromGrounding`.
#[test]
fn fixed_field_is_set_by_the_parser_and_exempt_from_grounding() {
    let text = "I got a bike for $300.";
    let prompt = SelectedTinyFactExtractor::render(
        &purchase_library(),
        &FactTemplateSelection { template: "purchase".into(), variant: None },
        text,
    )
    .unwrap();
    assert!(prompt.contains(r#""actor": """#));
    assert!(!prompt.contains(r#""action""#));
    let result = purchase_run(
        r#"{"purchase":[{"actor":"I","object":"a bike","when":"","where":"","outcome":"","price":"$300"},{"actor":"","object":"","when":"","where":"","outcome":"","price":""},{"actor":"I","action":"bought","object":"a bike","when":"","where":"","outcome":"","price":""}]}"#,
        text,
    );
    assert_eq!(result.canonical_candidates.len(), 1);
    assert_eq!(result.rejected_reasons, ["purchase:wrong_fields"]);
    let fact = &result.canonical_candidates[0];
    let payload = fact.canonical_value.template_payload.as_ref().unwrap();
    let expected: BTreeMap<String, String> = [
        ("actor", "I"), ("action", "bought"), ("object", "a bike"), ("when", ""), ("where", ""), ("outcome", ""),
        ("price", "$300"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    assert_eq!(payload.fields, expected);
    assert_eq!(
        (fact.candidate.subject.as_str(), fact.candidate.predicate.as_str(), fact.candidate.object.as_str()),
        ("I", "purchased", "a bike")
    );
    assert_eq!(fact.candidate.evidence_quote, "I got a bike for $300");
    assert!(validate_template_candidate(&fact.candidate, &fact.canonical_value, text, &purchase_library()));
    // The storage guard requires the fixed word exactly: a payload carrying another action is refused.
    let mut other = payload.clone();
    other.fields.insert("action".into(), "got".into());
    let other_value = template_canonical(other, &purchase_library()).unwrap();
    assert!(!validate_template_candidate(&fact.candidate, &other_value, text, &purchase_library()));
}
/// A purchase row with only the fixed action still satisfies the required field and projects to it.
#[test]
fn fixed_field_satisfies_the_required_field_and_the_projection() {
    let result = purchase_run(
        r#"{"purchase":[{"actor":"Ann","object":"","when":"","where":"","outcome":"","price":"$300"}]}"#,
        "Ann paid $300.",
    );
    let fact = &result.canonical_candidates[0].candidate;
    assert_eq!(
        (fact.subject.as_str(), fact.predicate.as_str(), fact.object.as_str()),
        ("Ann", "purchased", "bought")
    );
}
