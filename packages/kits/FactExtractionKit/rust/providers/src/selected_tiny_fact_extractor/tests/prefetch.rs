// codechi:test rit
use super::support::*;
use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use fact_extraction_kit::*;
use std::sync::Arc;

/// A prefetch runs each selector pass over every record before the next
/// pass, then Tiny on each routed entry's own span; the extraction reads
/// the prefetch. Swift twin: `SelectedTinyRecordRoutingTests`
/// `aPrefetchRunsEachPassOverEveryRecordAndTinyReadsTheEntrysSpan`.
#[test]
fn a_prefetch_runs_each_pass_over_every_record_and_tiny_reads_the_entrys_span() {
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let generated = log.clone();
    let provider = SelectedTinyFactExtractor::new(spec(), None, library(), Arc::new(TwoPass(log.clone(), before_jane)),
        Arc::new(move |prompt: &str, _: &FactWorkBudget| {
            let employer = if prompt.contains("Acme") { "Acme" } else { "Bolt" };
            generated.lock().unwrap().push(format!("generate:{employer}"));
            Ok(format!(r#"{{"occupation":[{{"subject":"Jane","value":"engineer","qualifier":"{employer}"}}]}}"#))
        }));
    let (first, second) = (request(), dated_request("Mia's birthday is today. Jane is an engineer at Bolt."));
    provider.prefetch(&[first.clone(), second], &FactBatchCancellation::new());
    let prefetched = log.lock().unwrap().clone();
    assert_eq!(prefetched, ["pass0:Jane", "pass0:Mia'", "pass1:Jane", "pass1:Mia'", "generate:Acme", "generate:Bolt"]);
    let result = provider.extract_shaped(&first).unwrap();
    assert_eq!(*log.lock().unwrap(), prefetched, "the extraction reads the prefetch and calls no model");
    // The prompt is the entry's span alone, and the row id names it.
    let objects: Vec<&str> = result.canonical_candidates.iter().map(|c| c.candidate.object.as_str()).collect();
    assert_eq!(objects, ["Acme"]);
    let payload = result.canonical_candidates[0].canonical_value.template_payload.as_ref().unwrap();
    assert_eq!(payload.source_row_id, "source#1");
    assert_eq!(payload.finder_confidence, Some(0.75));
    provider.end_prefetch();
}
/// ["a\0b", "c"] and ["a", "b\0c"] would share a key if the spans were
/// joined with NUL; each record keeps its own passes. Swift twin:
/// `recordsWhoseSpansJoinAlikeKeepTheirOwnPasses`.
#[test]
fn records_whose_spans_join_alike_keep_their_own_passes() {
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let provider = SelectedTinyFactExtractor::new(spec(), None, library(),
        Arc::new(TwoPass(log.clone(), |text| if text.contains("\u{0}b") { 3 } else { 1 })),
        Arc::new(|_: &str, _: &FactWorkBudget| Ok(r#"{"occupation":[]}"#.to_string())));
    provider.prefetch(&[dated_request("a\u{0}bc"), dated_request("ab\u{0}c")], &FactBatchCancellation::new());
    assert_eq!(log.lock().unwrap().iter().filter(|c| c.starts_with("pass0")).count(), 2);
    provider.end_prefetch();
}
/// A prefetch runs every request's finders, then every list entry, then
/// every stored candidate's score; the extraction then reads them and calls
/// no model, and ending the prefetch releases the judge's model. Swift
/// twin: `FactJudgeRuntimeTests` "a prefetch runs every finder, then every
/// Tiny entry, then every judge score".
#[test]
fn a_prefetch_runs_every_finder_then_every_entry_then_every_score_and_the_extraction_reads_them() {
    struct Logged(Arc<std::sync::Mutex<Vec<&'static str>>>);
    impl FactSpanListSelector for Logged {
        fn split(&self, text: &str, n: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> { FactSpanListSelector::split(&Selector(true), text, n) }
        fn find(&self, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
            self.0.lock().unwrap().push("find"); FactSpanListSelector::find(&Selector(true), text)
        }
    }
    impl FactJudge for Logged {
        fn judge(&self, _: &FactJudgeCandidate, _: &str, _: &FactSourceAccess) -> Result<FactJudgment, FactExtractionError> {
            self.0.lock().unwrap().push("judge"); Ok(FactJudgment::Local { confidence: 0.75 })
        }
        fn release_model(&self) { self.0.lock().unwrap().push("release"); }
    }
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let generated = log.clone();
    let provider = SelectedTinyFactExtractor::new(spec(), None, library(), Arc::new(Logged(log.clone())),
        Arc::new(move |prompt: &str, _: &FactWorkBudget| {
            generated.lock().unwrap().push("generate");
            Ok(if prompt.contains("\"birthday.relative\"") {
                "{\"birthday.relative\": [".into()
            } else {
                r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#.into()
            })
        })).with_judge(Arc::new(Logged(log.clone())), None);
    let reference = provider.extract_shaped(&request()).unwrap();
    log.lock().unwrap().clear();
    let (first, second) = (request(), dated_request("Jane is an engineer at Acme. Jane's birthday is next week."));
    provider.prefetch(&[first.clone(), second.clone()], &FactBatchCancellation::new());
    let prefetched = log.lock().unwrap().clone();
    assert_eq!(prefetched, ["find", "find", "generate", "generate", "generate", "generate", "judge", "judge"]);
    let result = provider.extract_shaped(&first).unwrap();
    provider.extract_shaped(&second).unwrap();
    assert_eq!(*log.lock().unwrap(), prefetched, "the extraction reads the prefetch and calls no model");
    assert_eq!(result.response.candidates, reference.response.candidates);
    assert_eq!(result.rejected_reasons, reference.rejected_reasons);
    provider.end_prefetch();
    assert_eq!(log.lock().unwrap().last(), Some(&"release"), "the judge lets go of its model once the batch is done");
    provider.extract_shaped(&first).unwrap();
    assert_eq!(log.lock().unwrap().len(), prefetched.len() + 5, "after the prefetch ends every stage runs again");
}
