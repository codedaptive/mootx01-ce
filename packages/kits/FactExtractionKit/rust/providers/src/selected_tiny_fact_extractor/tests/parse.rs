// codechi:test rit
use super::support::*;
use crate::selected_tiny_fact_extractor::grounding_text::GroundingText;
use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use fact_extraction_kit::*;
use std::sync::Arc;

/// Grounding and evidence use the same whole-word occurrence: "Russia"
/// grounds only at the later whole word, and the evidence quotes it, not
/// the earlier "Russian". Ranges are source char offsets after whitespace
/// collapse and lower-casing. The Swift twins are
/// `testEvidenceQuotesTheWholeWordOccurrence` and `groundingRangesAreSourceScalarOffsets`.
#[test]
fn evidence_quotes_the_whole_word_occurrence() {
    let text = "Russian tea first. Then Jane, an engineer, moved to Russia.";
    let r = SelectedTinyFactExtractor::new(
        spec(),
        None,
        library(),
        Arc::new(Listed(vec![FactTemplateFinding { template: "occupation".into(), variant: None, confidence: 0.5 }])),
        Arc::new(|_: &str, _: &FactWorkBudget| {
            Ok(r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Russia"}]}"#.into())
        }),
    )
    .extract_shaped(&dated_request(text))
    .unwrap();
    assert_eq!(r.rejected_reasons, Vec::<String>::new());
    assert_eq!(r.canonical_candidates[0].candidate.evidence_quote, "Jane, an engineer, moved to Russia");
    let grounding = GroundingText::new("  Zoë   ÉCRIT\tà São  Paulo ");
    assert_eq!(grounding.whole_word_range("zoë écrit"), Some(2..13));
    assert_eq!(grounding.whole_word_range("são paulo"), Some(16..26));
    assert_eq!(grounding.whole_word_range("Sã"), None);
    assert_eq!(grounding.whole_word_range("  "), None);
}
/// The text-first prompt (contract 2.0.0 C5 v2): the span, then the one
/// template's schema. Source metadata stays out of the model input and in
/// the canonical payload.
#[test]
fn text_first_prompt_keeps_context_out_of_model_and_in_canonical_payload() {
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        library(),
        Arc::new(Listed(vec![FactTemplateFinding { template: "birthday".into(), variant: Some("relative".into()), confidence: 1.0 }])),
        Arc::new(|prompt, _| {
            assert!(prompt.starts_with(&format!(
                "<|input|>\n### Text:\n{}\n\n### Template:\n{{\n    \"birthday.relative\": [\n",
                request().request.source_text
            )));
            assert!(prompt.ends_with("\n    ]\n}\n<|output|>"));
            assert!(!prompt.contains("2026-09-26"));
            assert!(!prompt.contains("speaker"));
            Ok(r#"{"birthday.relative":[{"subject":"Jane","value":"next week","qualifier":""}]}"#.into())
        }),
    );
    let result = provider.extract_shaped(&request()).unwrap();
    assert_eq!(result.canonical_candidates.len(), 1);
    let payload = result.canonical_candidates[0]
        .canonical_value
        .template_payload
        .as_ref()
        .unwrap();
    assert_eq!(payload.conversation_date.as_deref(), Some("2026-09-26"));
    assert_eq!(payload.speaker.as_deref(), Some("user"));
    assert_eq!(payload.fields["value"], "next week");
    assert_eq!(payload.source_row_id, "source#0");
}
/// Each canonical candidate's payload carries the confidence of the list
/// entry that routed its span to its template, beside the fact confidence,
/// which is the parser's 0.5 when no judge is configured. The Swift twin is
/// `testEachCandidateCarriesItsEntrysFinderConfidence`.
#[test]
fn each_candidate_carries_its_entrys_finder_confidence() {
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        library(),
        Arc::new(Selector(true)),
        Arc::new(|prompt, _| {
            Ok(if prompt.contains("\"birthday.relative\"") {
                r#"{"birthday.relative":[{"subject":"Jane","value":"next week","qualifier":""}]}"#
            } else {
                r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
            }
            .into())
        }),
    );
    let result = provider.extract_shaped(&request()).unwrap();
    let payloads: Vec<&FactTemplatePayload> = result
        .canonical_candidates
        .iter()
        .map(|c| c.canonical_value.template_payload.as_ref().unwrap())
        .collect();
    assert_eq!(payloads.iter().map(|p| p.template.as_str()).collect::<Vec<_>>(), ["birthday", "occupation"]);
    assert_eq!(payloads.iter().map(|p| p.finder_confidence).collect::<Vec<_>>(), [Some(1.0), Some(0.75)]);
    assert_eq!(payloads.iter().map(|p| p.confidence).collect::<Vec<_>>(), [Some(0.5), Some(0.5)]);
    assert_eq!(result.canonical_candidates.iter().map(|c| c.candidate.confidence).collect::<Vec<_>>(), [0.5, 0.5]);
    let json = serde_json::to_value(payloads[1]).unwrap();
    assert_eq!((json["finder_confidence"].as_f64(), json["confidence"].as_f64()), (Some(0.75), Some(0.5)));
    assert!(json.get("finderConfidence").is_none());
}
#[test]
fn a_birthday_selected_without_a_variant_is_kept_when_its_date_has_any_birthday_precision() {
    let run = |date: &'static str| {
        SelectedTinyFactExtractor::new(
            spec(),
            None,
            library().without_variants(),
            Arc::new(TemplatesOnly),
            Arc::new(move |_: &str, _: &FactWorkBudget| {
                Ok(format!(r#"{{"birthday":[{{"subject":"Jane","value":"{date}","qualifier":""}}]}}"#))
            }),
        )
        .extract_shaped(&dated_request(&format!("Jane's birthday is {date}. Jane works at Acme.")))
        .unwrap()
    };
    // The Swift twin checks the same dates.
    for date in ["June 14", "June", "next week", "June 14, 1990"] {
        let kept = run(date);
        assert_eq!(kept.canonical_candidates.len(), 1, "{date}: {:?}", kept.rejected_reasons);
        assert_eq!(kept.canonical_candidates[0].canonical_value.template_payload.as_ref().unwrap().variant, None);
    }
    // Grounded in the source but no birthday precision.
    assert_eq!(run("Acme").rejected_reasons, ["birthday:invalid_birthday_precision"]);
}
#[test]
fn model_aliases_roundtrip_to_canonical_and_reject_unmapped_fields() {
    let lib = alias_library();
    let selection = FactTemplateSelection {
        template: "birthday".into(),
        variant: Some("relative".into()),
    };
    let prompt =
        SelectedTinyFactExtractor::render(&lib, &selection, &request().request.source_text).unwrap();
    assert!(prompt.contains("\n{\n    \"Birthdays\": [\n"));
    assert!(prompt.contains("Whose birthday"));
    assert!(!prompt.contains("\"value\""));
    assert!(prompt.ends_with("\n<|output|>"));
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        lib,
        Arc::new(Selector(false)),
        Arc::new(|_, _| panic!("parse-only")),
    );
    let good = r#"{"Birthdays":[{"Whose birthday":"Jane","When is the birthday relative to now":"next week","Birthday note":""}]}"#;
    let (facts, errors) = provider
        .parse(good, &selection, &request().request.source_text, Some("2026-09-26"), None, "row")
        .unwrap();
    assert!(errors.is_empty());
    assert_eq!(facts.len(), 1);
    let payload = facts[0].canonical_value.template_payload.as_ref().unwrap();
    assert_eq!(payload.fields["subject"], "Jane");
    // The payload carries its template's library bit; the extractor exposes the table.
    assert_eq!(payload.bit, Some(2));
    assert_eq!(provider.template_library().map(FactTemplateLibrary::template_bits), Some([("birthday".to_string(), 2), ("occupation".to_string(), 9)].into()));
    assert_eq!(payload.fields["value"], "next week");
    assert!(!payload.fields.contains_key("Whose birthday"));
    let wrong = r#"{"Birthdays":[{"subject":"Jane","When is the birthday relative to now":"next week","Birthday note":""}]}"#;
    let (facts, errors) = provider
        .parse(wrong, &selection, &request().request.source_text, None, None, "row")
        .unwrap();
    assert!(facts.is_empty());
    assert_eq!(errors, vec!["birthday.relative:wrong_fields"]);
}
/// Two list entries whose templates share a model list alias are two
/// calls, each parsed under its own field aliases; one template per call
/// cannot collide.
#[test]
fn entries_sharing_a_model_list_alias_are_generated_and_parsed_separately() {
    let mut lib = alias_library();
    lib.templates
        .get_mut("occupation")
        .unwrap()
        .model_list_alias = Some("Birthdays".into());
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        lib,
        Arc::new(Selector(true)),
        Arc::new(|prompt, _| {
            Ok(if prompt.contains("Whose birthday") {r#"{"Birthdays":[{"Whose birthday":"Jane","When is the birthday relative to now":"next week","Birthday note":""}]}"#}else{r#"{"Birthdays":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#}.into())
        }),
    );
    let result = provider.extract_shaped(&request()).unwrap();
    assert_eq!(result.canonical_candidates.len(), 2);
    assert_eq!(result.stop_reason, None);
}
#[test]
fn library_rejects_unknown_empty_or_colliding_model_field_aliases() {
    for aliases in [
        [("unknown".into(), "x".into())].into(),
        [("subject".into(), "".into())].into(),
        [("subject".into(), "value".into())].into(),
    ] {
        let mut lib = library();
        lib.templates
            .get_mut("birthday")
            .unwrap()
            .variants
            .get_mut("relative")
            .unwrap()
            .model_field_aliases = aliases;
        assert!(
            FactTemplateLibrary::new(lib.templates.into_values().collect(), "test".into())
                .is_err()
        );
    }
}
#[test]
fn birthday_variant_precision_rejects_age_and_preserves_explicit_precision() {
    let payload = |variant: &str, date: &str| FactTemplatePayload {
        template: "birthday".into(),
        variant: Some(variant.into()),
        parent: "Demographics".into(),
        fields: [
            ("subject".into(), "Laura".into()),
            ("value".into(), date.into()),
            ("qualifier".into(), String::new()),
        ]
        .into(),
        conversation_date: Some("2026-09-26".into()),
        speaker: None,
        source_row_id: "row".into(),
        library_digest: "test".into(),
        bit: Some(2),
        confidence: None,
        finder_confidence: None,
    };
    assert!(!valid_template_variant(&payload("relative", "30th")));
    assert!(valid_template_variant(&payload("relative", "next week")));
    assert!(valid_template_variant(&payload("month_only", "June")));
    assert!(!valid_template_variant(&payload("full_date", "June 14")));
    assert!(valid_template_variant(&payload(
        "full_date",
        "June 14 2000"
    )));
}
