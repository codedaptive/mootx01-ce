// codechi:test rit
use fact_extraction_kit::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

use super::support::{extractor, extractor_over, request, request_over, Span};

/// Scores a candidate 0.1 in the span `low_in` and 0.9 elsewhere, and
/// records every candidate it saw.
struct SpanJudge {
    low_in: String,
    seen: Mutex<Vec<String>>,
}
impl FactJudge for SpanJudge {
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        self.seen.lock().unwrap().push(format!("{}:{span_text}", candidate.template));
        assert_eq!(candidate.variant, None);
        Ok(FactJudgment::Local { confidence: if span_text == self.low_in { 0.1 } else { 0.9 } })
    }
}

/// Only a candidate that will be stored is judged: a repeat from a later span
/// keeps its first span's confidence. The Swift twin is `repeatIsNotJudged`.
#[test]
fn a_repeat_is_not_judged_and_keeps_its_first_spans_confidence() {
    let judge = Arc::new(SpanJudge { low_in: "Maya is 34. ".into(), seen: Mutex::new(vec![]) });
    let result = extractor(Some(judge.clone())).extract_shaped(&request()).unwrap();
    let maya: Vec<_> = result
        .canonical_candidates
        .iter()
        .filter(|c| {
            let fields = &c.canonical_value.template_payload.as_ref().unwrap().fields;
            fields.get("subject").map(String::as_str) == Some("Maya") && fields.get("value").map(String::as_str) == Some("34")
        })
        .collect();
    assert_eq!(maya.len(), 1);
    assert_eq!(maya[0].canonical_value.template_payload.as_ref().unwrap().source_row_id, "source#0");
    assert_eq!(maya[0].candidate.confidence, 0.1);
    assert_eq!(result.rejected_reasons, ["age:ungrounded"]);
    assert_eq!(
        *judge.seen.lock().unwrap(),
        ["age:Maya is 34. ", "occupation:Maya works at Acme as a nurse. ", "age:Leo is 29. "]
    );
}

struct ThrowingJudge(fn() -> FactExtractionError);
impl FactJudge for ThrowingJudge {
    fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
        Err((self.0)())
    }
}

/// Every judge error but `Unavailable` fails the source as `InferenceFailed`
/// and never triggers a subdivision; `Unavailable` (the judge's runtime could
/// not run it now) propagates, so the source waits. The Swift twin is
/// `judgeErrorFailsTheSource`.
#[test]
fn every_judge_error_but_unavailable_fails_the_source_as_inference_failed() {
    let errors: [fn() -> FactExtractionError; 2] = [
        || FactExtractionError::NeedsSubdivision("judge".into()),
        || FactExtractionError::InferenceFailed("judge".into()),
    ];
    for error in errors {
        let result = extractor(Some(Arc::new(ThrowingJudge(error)))).extract_shaped(&request());
        assert!(
            matches!(&result, Err(FactExtractionError::InferenceFailed(reason)) if reason.starts_with("judge: ")),
            "{result:?}"
        );
    }
    let result = extractor(Some(Arc::new(ThrowingJudge(|| FactExtractionError::Unavailable("judge".into()))))).extract_shaped(&request());
    assert_eq!(result.err(), Some(FactExtractionError::Unavailable("judge: judge".into())));
}

const TWO_ENTRY_TEXT: &str = "Maya is 34. Maya works at Acme as a nurse.";
fn two_entry_span() -> Vec<Span> {
    vec![Span {
        text: TWO_ENTRY_TEXT.into(),
        templates: vec!["age".into(), "occupation".into()],
        raw: r#"{"age":[{"subject":"Maya","value":"34","qualifier":""}],"occupation":[{"subject":"Maya","value":"nurse","qualifier":"Acme"}]}"#.into(),
    }]
}

/// A judge error on the first of a span's two list entries fails the source
/// before the second entry generates. The Swift twin is
/// `judgeErrorOnTheFirstOfTwoEntriesFailsTheSource`.
#[test]
fn a_judge_error_on_the_first_of_two_entries_fails_the_source_before_the_second_generates() {
    let calls = Arc::new(AtomicUsize::new(0));
    let judge: Arc<dyn FactJudge> = Arc::new(ThrowingJudge(|| FactExtractionError::NeedsSubdivision("judge".into())));
    let result =
        extractor_over(Some(judge), two_entry_span, calls.clone()).extract_shaped(&request_over(TWO_ENTRY_TEXT.into()));
    assert!(
        matches!(&result, Err(FactExtractionError::InferenceFailed(reason)) if reason.starts_with("judge: ")),
        "{result:?}"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
