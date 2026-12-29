// codechi:test rit
use std::sync::Arc;
use fact_extraction_kit::{FactExtractionError,FactExtractionRequest,FactExtractor,FactWorkBudget};
use model_runtime_kit::RuntimeFailure;

use super::map_error::map_error;
use super::test_support::{extractor, Unreachable};
use super::RuntimeFactExtractor;

#[test]
fn the_default_deadline_covers_a_generation_to_the_output_cap() {
    // Swift twin: RuntimeFactExtractorDeadlineTests.
    assert_eq!(RuntimeFactExtractor::default_deadline_millis(0), 60_000);
    assert_eq!(RuntimeFactExtractor::default_deadline_millis(1024), 162_400);
}
/// The request's deadline (60 s plus 100 ms per output token when the
/// budget states none) travels in the rendered envelope to the engine and
/// its worker client. Swift twin:
/// `RuntimeFactExtractorEnvelopeTests` "The request's deadline travels to the engine ...".
#[test]
fn the_request_deadline_travels_to_the_worker() {
    use model_runtime_kit::*;
    use std::sync::{Mutex, atomic::AtomicBool};
    struct Capture(Arc<Mutex<Option<Vec<u8>>>>);
    impl ModelRuntimeBackend for Capture {
        fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
            Err(RuntimeFailure::UnsupportedPackage)
        }
        fn generate(&mut self, request: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
            *self.0.lock().unwrap() = Some(request.rendered_input.clone());
            Ok(RuntimeGeneration { bytes: br#"{"rawOutput":"{}"}"#.to_vec(), stop_reason: "complete".into(),
                input_tokens: None, output_tokens: None })
        }
        fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
            RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
        }
        fn unload(&mut self) {}
    }
    struct Factory(Arc<Mutex<Option<Vec<u8>>>>);
    impl ModelRuntimeBackendFactory for Factory {
        fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
            Ok(Box::new(Capture(self.0.clone())))
        }
    }
    let captured = Arc::new(Mutex::new(None));
    let (extractor, root) = extractor(Arc::new(Factory(captured.clone())), 1 << 30);
    let before = now_millis();
    let budget = FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 1, maximum_facts: 8, deadline_unix_milliseconds: None };
    assert_eq!(extractor.generate_prompt("prompt", &budget).unwrap(), "{}");
    let rendered: serde_json::Value = serde_json::from_slice(captured.lock().unwrap().as_ref().unwrap()).unwrap();
    let deadline = rendered["deadlineUnixMilliseconds"].as_i64().expect("the envelope carries the deadline");
    assert!(deadline >= before + 162_400 && deadline <= now_millis() + 162_400, "{deadline}");
    let _ = std::fs::remove_dir_all(&root);
}
/// A budget deadline already past is timed out before the runtime admits
/// the request, with the same text as Swift. Swift twin:
/// `RuntimeFactExtractorDeadlineTests.aPastDeadlineIsTimedOutBeforeAdmission`.
#[test]
fn a_past_deadline_is_timed_out_before_admission() {
    let (extractor, root) = extractor(Arc::new(Unreachable), 1 << 30);
    let budget = FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 1, maximum_facts: 8, deadline_unix_milliseconds: Some(0) };
    assert_eq!(extractor.generate_prompt("prompt", &budget),
        Err(FactExtractionError::TimedOut("shaped request deadline elapsed".into())));
    let _ = std::fs::remove_dir_all(&root);
}
/// A manager that admits 512 bytes refuses the stub package's 1,024-byte
/// peak at reserve, before any backend loads: both a shaped prompt and an
/// extraction are unavailable, so the work stays queued. Swift twin:
/// `RuntimeFactExtractorEnvelopeTests.aRequestTheBudgetCannotAdmitIsUnavailable`.
#[test]
fn a_request_the_budget_cannot_admit_is_unavailable() {
    let (extractor, root) = extractor(Arc::new(Unreachable), 512);
    let denied = || FactExtractionError::Unavailable("runtime capacity denied".into());
    let budget = FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 1, maximum_facts: 8, deadline_unix_milliseconds: None };
    assert_eq!(extractor.generate_prompt("prompt", &budget), Err(denied()));
    let request = FactExtractionRequest { source_id: "source".into(), source_digest: "digest".into(),
        source_text: "text".into(), eligible_source_spans: vec![], maximum_facts: 4 };
    assert_eq!(FactExtractor::extract(&extractor, &request).map(|_| ()), Err(denied()));
    let _ = std::fs::remove_dir_all(&root);
}
/// The exchange watchdog of the worker client and the mootai child is the
/// time left to the request's deadline, clamped to 0 ms..=1 day, plus a 10 s
/// grace, so at most 86,410 s (the flat request timeout only without a
/// deadline). Swift twin: the code
/// `MootAIChild.exchangeTimeout` (ModelRuntimeKit); no Swift unit test, the
/// integration test `mootaiShapedExchangeWaitsForItsDeadline` runs it.
#[test]
fn the_exchange_watchdog_follows_the_request_deadline() {
    use model_runtime_kit::mootai_child::exchange_timeout;
    use std::time::Duration;
    let now = 1_800_000_000_000i64;
    assert_eq!(exchange_timeout(None, Duration::from_secs(60), now), Duration::from_secs(60));
    assert_eq!(exchange_timeout(Some(now + 162_400), Duration::from_secs(60), now), Duration::from_millis(172_400));
    assert_eq!(exchange_timeout(Some(now - 5_000), Duration::from_secs(60), now), Duration::from_secs(10));
    assert_eq!(exchange_timeout(Some(i64::MAX), Duration::from_secs(60), now), Duration::from_secs(86_410));
}
#[test]
fn a_reserved_marker_is_an_invalid_request() {
    assert!(matches!(map_error(RuntimeFailure::ReservedMarker), FactExtractionError::InvalidRequest(_)));
}
/// An engine refusal ends a load or a run as `ResourceDenied`; `map_error`
/// makes it `Unavailable`, so the work stays queued. This is the mapping half
/// of Swift's `RuntimeFactExtractorEnvelopeTests.anEngineRefusalIsUnavailable`,
/// which drives a refusing backend through the extractor; the extractor-level
/// refusal here is the reserve refusal of
/// `a_request_the_budget_cannot_admit_is_unavailable`.
#[test]
fn an_engine_refusal_is_unavailable() {
    assert_eq!(map_error(RuntimeFailure::ResourceDenied),
        FactExtractionError::Unavailable("runtime capacity denied".into()));
}

/// A load failure is unavailable, a cancellation fails the inference and a
/// runtime deadline times out, with the same text as Swift.
/// Swift twin: `RuntimeFactExtractorMapErrorTests.aRuntimeFailureMapsToItsExtractionError`.
#[test]
fn a_runtime_failure_maps_to_its_extraction_error() {
    for (failure, expected) in [
        (RuntimeFailure::UnavailableBackend, FactExtractionError::Unavailable("model runtime: unavailableBackend".into())),
        (RuntimeFailure::AssetMismatch, FactExtractionError::Unavailable("model runtime: assetMismatch".into())),
        (RuntimeFailure::Cancelled, FactExtractionError::InferenceFailed("runtime request cancelled".into())),
        (RuntimeFailure::DeadlineExceeded, FactExtractionError::TimedOut("runtime deadline exceeded".into())),
    ] {
        assert_eq!(map_error(failure.clone()), expected, "{failure:?}");
    }
}
