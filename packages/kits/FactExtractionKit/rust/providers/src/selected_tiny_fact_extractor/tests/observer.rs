// codechi:test rit
use super::support::*;
use crate::selected_tiny_fact_extractor::SelectedTinyFactExtractor;
use fact_extraction_kit::*;
use std::sync::Arc;

/// An extraction reports its record, then each entry's generation and
/// parse and each scored candidate, once, in send order; each model call
/// as it returns. Swift twin: `FactExtractionObserverTests`
/// "an extraction reports ... once, in send order".
#[test]
fn observer_sees_each_stage_once_in_send_order() {
    let recorder = Arc::new(Recorder::default());
    let result = observed(recorder.clone()).extract_shaped(&request()).unwrap();
    assert_eq!(result.canonical_candidates.len(), 2);
    let events = recorder.0.lock().unwrap().clone();
    let calls = calls(&events);
    use FactExtractionStage::*;
    assert_eq!(calls.iter().map(|c| c.0).collect::<Vec<_>>(), [Find, Generate, Judge, Generate, Judge]);
    let reports: Vec<&FactExtractionObservation> =
        events.iter().filter(|e| !matches!(e, FactExtractionObservation::ModelCall { .. })).collect();
    assert_eq!(reports.len(), 5, "{reports:?}");
    match reports[0] {
        FactExtractionObservation::Record { source_id, spans, route, finder_seconds } => {
            assert_eq!((source_id.as_str(), spans.len(), route.entries.len(), route.groups.len()), ("source", 1, 2, 0));
            assert_eq!(*finder_seconds, calls[0].1);
        }
        other => panic!("{other:?}"),
    }
    match reports[1] {
        FactExtractionObservation::Generation { span, selection, raw, seconds, accepted, refusals, .. } => {
            assert_eq!((*span, selection.key().as_str()), (0, "birthday.relative"));
            assert!(raw.as_deref().is_some_and(|r| r.contains("next week")));
            assert_eq!(*seconds, calls[1].1);
            assert_eq!(accepted.len(), 1);
            assert_eq!(accepted[0].fields.get("value").map(String::as_str), Some("next week"));
            assert!(refusals.is_empty());
        }
        other => panic!("{other:?}"),
    }
    match reports[2] {
        FactExtractionObservation::Judged { selection, confidence, seconds, .. } => {
            assert_eq!((selection.key().as_str(), *confidence, *seconds), ("birthday.relative", 0.75, calls[2].1));
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(reports[3], FactExtractionObservation::Generation { selection, .. } if selection.template == "occupation"));
    assert!(matches!(reports[4], FactExtractionObservation::Judged { selection, .. } if selection.template == "occupation"));
}
/// A prefetch reports only its model calls; the extraction then reports
/// what the prefetch kept, once, with the calls' seconds.
#[test]
fn observer_sees_a_prefetchs_calls_and_the_extraction_once() {
    let recorder = Arc::new(Recorder::default());
    let extractor = observed(recorder.clone());
    extractor.prefetch(&[request()], &FactBatchCancellation::new());
    let prefetched = recorder.0.lock().unwrap().clone();
    assert!(prefetched.iter().all(|e| matches!(e, FactExtractionObservation::ModelCall { .. })));
    use FactExtractionStage::*;
    assert_eq!(calls(&prefetched).iter().map(|c| c.0).collect::<Vec<_>>(), [Find, Generate, Generate, Judge, Judge]);
    extractor.extract_shaped(&request()).unwrap();
    extractor.end_prefetch();
    let after: Vec<FactExtractionObservation> = recorder.0.lock().unwrap()[prefetched.len()..].to_vec();
    assert!(calls(&after).is_empty(), "the extraction read every answer the prefetch kept");
    assert_eq!(after.len(), 5);
    assert!(matches!(&after[1], FactExtractionObservation::Generation { seconds, .. } if *seconds == calls(&prefetched)[1].1));
    assert!(matches!(&after[2], FactExtractionObservation::Judged { seconds, .. } if *seconds == calls(&prefetched)[3].1));
}
/// A cancelled batch's prefetch calls no further model.
#[test]
fn a_cancelled_prefetch_calls_no_model() {
    let recorder = Arc::new(Recorder::default());
    let cancellation = FactBatchCancellation::new();
    cancellation.cancel();
    observed(recorder.clone()).prefetch(&[request()], &cancellation);
    assert!(recorder.0.lock().unwrap().is_empty());
}
/// An entry whose generation asks for a subdivision is reported with no
/// raw output and the `incomplete_output` refusal. Swift
/// twin: `FactExtractionObserverTests` "an entry whose generation asks for
/// a subdivision ...".
#[test]
fn observer_reports_a_subdivision_as_incomplete_output() {
    let recorder = Arc::new(Recorder::default());
    let extractor = SelectedTinyFactExtractor::new(spec(), None, library(), Arc::new(Selector(true)), Arc::new(|prompt, _| {
        if prompt.contains("\"birthday.relative\"") {
            Err(FactExtractionError::NeedsSubdivision("output ended without a complete JSON object".into()))
        } else {
            Ok(r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#.into())
        }
    })).with_observer(recorder.clone());
    let result = extractor.extract_shaped(&request()).unwrap();
    assert_eq!(result.rejected_reasons, ["birthday.relative:incomplete_output"]);
    let events = recorder.0.lock().unwrap().clone();
    let first = events.iter().find(|e| matches!(e, FactExtractionObservation::Generation { .. })).unwrap();
    match first {
        FactExtractionObservation::Generation { selection, raw, accepted, refusals, .. } => {
            assert_eq!(selection.key(), "birthday.relative");
            assert!(raw.is_none() && accepted.is_empty());
            assert_eq!(refusals, &["birthday.relative:incomplete_output"]);
        }
        other => panic!("{other:?}"),
    }
}
