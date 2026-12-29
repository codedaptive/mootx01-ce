// codechi:test rit
use super::support::*;
use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use fact_extraction_kit::*;
use std::sync::Arc;

/// One generation per list entry, in list order. An entry whose output is
/// not complete JSON is refused by name and the next entry still runs. The
/// Swift twin is `testEachListEntryIsOneCallAndIncompleteOutputRefusesOnlyThatEntry`.
#[test]
fn each_list_entry_is_one_call_and_incomplete_output_refuses_only_that_entry() {
    let prompts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = prompts.clone();
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        library(),
        Arc::new(Selector(true)),
        Arc::new(move |prompt: &str, _: &FactWorkBudget| {
            seen.lock().unwrap().push(prompt.to_string());
            Ok(if prompt.contains("\"birthday.relative\"") {
                "{\"birthday.relative\": [".into()
            } else {
                r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"},{"subject":"Jane","value":"invented","qualifier":"Acme"}]}"#.into()
            })
        }),
    );
    let r = provider.extract_shaped(&request()).unwrap();
    let text = &request().request.source_text;
    let prompts = prompts.lock().unwrap();
    assert_eq!(prompts.len(), 2);
    let birthday = FactTemplateSelection { template: "birthday".into(), variant: Some("relative".into()) };
    let occupation = FactTemplateSelection { template: "occupation".into(), variant: None };
    assert_eq!(prompts[0], SelectedTinyFactExtractor::render(&library(), &birthday, text).unwrap());
    assert_eq!(prompts[1], SelectedTinyFactExtractor::render(&library(), &occupation, text).unwrap());
    assert_eq!(r.rejected_reasons, ["birthday.relative:incomplete_output", "occupation:ungrounded"]);
    assert_eq!(r.stop_reason, None);
    assert_eq!(r.canonical_candidates.len(), 1);
    let job = &r.canonical_candidates[0];
    assert_eq!(job.candidate.predicate, "works_at");
    assert_eq!(job.canonical_value.template_payload.as_ref().unwrap().fields["value"], "engineer");
    assert!(validate_template_candidate(&job.candidate, &job.canonical_value, text, &library()));
}
/// A generation that fails as a subdivision request is that entry's
/// incomplete output; any other error, a malformed worker response
/// included, fails the source. The Swift twin is
/// `testGenerationErrorsRefuseTheEntryOrFailTheSource`.
#[test]
fn generation_errors_refuse_the_entry_or_fail_the_source() {
    let run = |error: fn() -> FactExtractionError| {
        SelectedTinyFactExtractor::new(
            spec(),
            None,
            library(),
            Arc::new(Selector(true)),
            Arc::new(move |prompt: &str, _: &FactWorkBudget| {
                if prompt.contains("\"birthday.relative\"") {
                    Err(error())
                } else {
                    Ok(r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#.into())
                }
            }),
        )
        .extract_shaped(&request())
    };
    let r = run(|| FactExtractionError::NeedsSubdivision("native request exceeded the model context or output budget".into()))
        .unwrap();
    assert_eq!(r.rejected_reasons, ["birthday.relative:incomplete_output"]);
    assert_eq!(r.canonical_candidates.len(), 1);
    let failures: [fn() -> FactExtractionError; 2] = [
        || FactExtractionError::MalformedResponse("NuExtract worker response protocol or request identity mismatch".into()),
        || FactExtractionError::InferenceFailed("engine".into()),
    ];
    for failure in failures {
        assert_eq!(run(failure).unwrap_err(), failure());
    }
}
/// An output whose root is not the template's single key, or whose value
/// is not a list, is a wrong key for that entry; `[]` holds nothing.
#[test]
fn a_wrong_key_refuses_the_entry_and_an_empty_list_holds_nothing() {
    for (raw, reasons) in [
        (r#"{"occupations":[]}"#, vec!["occupation:wrong_key"]),
        (r#"{"occupation":[],"birthday":[]}"#, vec!["occupation:wrong_key"]),
        (r#"{"occupation":{"subject":"Jane"}}"#, vec!["occupation:wrong_key"]),
        (r#""occupation""#, vec!["occupation:wrong_key"]),
        (r#"{"occupation":[]}"#, vec![]),
    ] {
        let r = SelectedTinyFactExtractor::new(
            spec(),
            None,
            library(),
            Arc::new(Listed(vec![FactTemplateFinding { template: "occupation".into(), variant: None, confidence: 0.5 }])),
            Arc::new(move |_: &str, _: &FactWorkBudget| Ok(raw.to_string())),
        )
        .extract_shaped(&request())
        .unwrap();
        assert_eq!(r.rejected_reasons, reasons, "{raw}");
        assert!(r.canonical_candidates.is_empty());
    }
}
#[test]
fn empty_selection_never_generates() {
    let provider = SelectedTinyFactExtractor::new(
        spec(),
        None,
        library(),
        Arc::new(Selector(false)),
        Arc::new(|_, _| panic!("empty selector must not generate")),
    );
    assert_eq!(
        provider.extract_shaped(&request()).unwrap().outcome,
        ShapedFactOutcome::CompleteEmpty
    );
}
/// A list that repeats an entry, or carries a confidence outside 0..=1, is
/// the selector breaking its contract: it is refused before anything is
/// generated. The Swift twin is `testAListThatBreaksItsContractIsRefused`.
#[test]
fn a_list_that_breaks_its_contract_is_refused() {
    let entry = |confidence: f64| FactTemplateFinding { template: "occupation".into(), variant: None, confidence };
    for list in [vec![entry(0.5), entry(0.75)], vec![entry(1.5)]] {
        let provider = SelectedTinyFactExtractor::new(
            spec(),
            None,
            library(),
            Arc::new(Listed(list)),
            Arc::new(|_, _| panic!("must not generate")),
        );
        assert_eq!(
            provider.extract_shaped(&request()).unwrap_err(),
            FactExtractionError::InvalidRequest("selector list contract mismatch".into())
        );
    }
}
