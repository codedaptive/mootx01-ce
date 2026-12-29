// codechi:test rit
use super::support::{stand_in_selector, CountingRuntime};
use super::*;

#[test]
fn find_refuses_an_over_window_span_before_the_runtime() {
    let fixture = ArcticLoadFixture::new();
    let selector = stand_in_selector(&fixture);
    let words = |count: usize| vec!["hello"; count].join(" ");
    let over = (1..=1024).find(|&count| selector.policy.check_source_window(&words(count)).is_err())
        .expect("the policy refuses some span of at most 1024 words");
    let mut failures = Vec::new();
    for (name, count, refused) in [
        ("within window", over - 1, false),
        ("over window", over, true),
    ] {
        let text = words(count);
        let row = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let runtime = CountingRuntime::default();
            let result = selector.find_on(&runtime, &text);
            let calls = if refused { 0 } else { 1 };
            assert_eq!(runtime.register.get(), calls, "{name}: register calls");
            assert_eq!(runtime.reserve.get(), calls, "{name}: reserve calls");
            assert_eq!(runtime.session.get(), calls, "{name}: session calls");
            assert_eq!(runtime.classify.get(), calls, "{name}: classify calls");
            assert_eq!(runtime.release.get(), calls, "{name}: release calls");
            if refused {
                assert!(matches!(&result, Err(FactExtractionError::InvalidRequest(message)) if message == "selector source exceeds 512 tokens"), "{name}: {result:?}");
            } else {
                assert_eq!(result.unwrap(), vec![FactTemplateFinding { template: "age".into(), variant: None, confidence: 0.9 }], "{name}: findings");
            }
        }));
        if row.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn find_maps_each_runtime_failure() {
    let fixture = ArcticLoadFixture::new();
    let selector = stand_in_selector(&fixture);
    let mut failures = Vec::new();
    for (failure, expected) in [
        (RuntimeFailure::RequestLimitExceeded, FactExtractionError::NeedsSubdivision("Arctic selector: requestLimitExceeded".into())),
        (RuntimeFailure::ResourceDenied, FactExtractionError::Unavailable("Arctic selector: resourceDenied".into())),
        (RuntimeFailure::UnavailableBackend, FactExtractionError::Unavailable("Arctic selector: unavailableBackend".into())),
        (RuntimeFailure::UnsupportedPackage, FactExtractionError::Unavailable("Arctic selector: unsupportedPackage".into())),
        (RuntimeFailure::AssetMismatch, FactExtractionError::Unavailable("Arctic selector: assetMismatch".into())),
        (RuntimeFailure::DeadlineExceeded, FactExtractionError::TimedOut("Arctic selector: deadlineExceeded".into())),
        (RuntimeFailure::MalformedOutput, FactExtractionError::MalformedResponse("Arctic selector: malformedOutput".into())),
        (RuntimeFailure::ReservedMarker, FactExtractionError::InvalidRequest("Arctic selector: reservedMarker".into())),
        (RuntimeFailure::Cancelled, FactExtractionError::InferenceFailed("Arctic selector: cancelled".into())),
        (RuntimeFailure::InferenceFailed, FactExtractionError::InferenceFailed("Arctic selector: inferenceFailed".into())),
    ] {
        let row = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let runtime = CountingRuntime { classify_failure: Some(failure.clone()), ..Default::default() };
            let result = selector.find_on(&runtime, "hello");
            assert_eq!(runtime.classify.get(), 1, "{failure:?}: classify calls");
            assert_eq!(runtime.release.get(), 1, "{failure:?}: release calls");
            assert_eq!(result.unwrap_err(), expected, "{failure:?}: error");
        }));
        if row.is_err() { failures.push(failure); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
