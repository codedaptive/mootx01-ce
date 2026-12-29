// codechi:test rit
use super::*;

// MARK: - §1-rust-force-test: provider opt-out forced via open_with_provider seam
//
// A ThrowingFloatProvider whose embed_float always errors is injected via the
// test-only Corpus::open_with_provider constructor. This makes the
// UnavailableProviderOptOut path force-testable without modifying production code.

/// §1-rust-force: ThrowingFloatProvider forces UnavailableProviderOptOut + dark_provider counter.
#[test]
fn float_lane_outcome_provider_opt_out_forced() {
    use intellectus_lib::{StatSample, StatsSink};
    use std::sync::Arc as StdArc;

    #[derive(Default)]
    struct VecSink(std::sync::Mutex<Vec<StatSample>>);
    impl StatsSink for VecSink {
        fn receive(&self, s: StatSample) { self.0.lock().unwrap().push(s); }
    }
    fn count_metric(sink: &VecSink, name: &str) -> usize {
        sink.0.lock().unwrap().iter().filter(|s| {
            matches!(s, StatSample::Metric { name: n, .. } if n == name)
        }).count()
    }

    let _telemetry = telemetry_lock();

    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));

    // Inject the throwing provider via the test seam.
    let corpus = Corpus::open_with_provider(storage, Box::new(ThrowingFloatProvider))
        .expect("open_with_provider must succeed");

    let sink = StdArc::new(VecSink::default());
    Intellectus::install(sink.clone() as StdArc<dyn StatsSink>);
    Intellectus::set_enabled(true);

    let outcome = corpus.float_nearest("provider opt-out force test", 5);

    assert!(
        matches!(outcome, FloatLaneOutcome::UnavailableProviderOptOut),
        "ThrowingFloatProvider must produce UnavailableProviderOptOut; got {:?}", outcome
    );
    // dark_provider counter must have moved exactly once.
    let dp = count_metric(&sink, "corpus.float_lane.dark_provider");
    assert_eq!(dp, 1,
        "corpus.float_lane.dark_provider must be emitted once; got {}", dp);
    // dark_no_rows must NOT move — provider threw before the store was reached.
    assert_eq!(count_metric(&sink, "corpus.float_lane.dark_no_rows"), 0,
        "dark_no_rows must be 0 when provider throws");
    assert_eq!(count_metric(&sink, "corpus.float_lane.store_error"), 0,
        "store_error must be 0 on opt-out path");
    assert_eq!(count_metric(&sink, "corpus.float_lane.hit"), 0,
        "hit counter must be 0 on opt-out path");
}

/// §1-rust-force monitoring off: dark_provider counter not emitted when monitoring disabled.
#[test]
fn float_lane_outcome_provider_opt_out_forced_monitoring_off() {
    use intellectus_lib::{StatSample, StatsSink};
    use std::sync::Arc as StdArc;

    #[derive(Default)]
    struct VecSink(std::sync::Mutex<Vec<StatSample>>);
    impl StatsSink for VecSink {
        fn receive(&self, s: StatSample) { self.0.lock().unwrap().push(s); }
    }

    let _telemetry = telemetry_lock();
    Intellectus::set_enabled(false);

    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    let corpus = Corpus::open_with_provider(storage, Box::new(ThrowingFloatProvider))
        .expect("open_with_provider must succeed");

    let sink = StdArc::new(VecSink::default());
    Intellectus::install(sink.clone() as StdArc<dyn StatsSink>);

    let outcome = corpus.float_nearest("monitoring off test", 5);

    assert!(
        matches!(outcome, FloatLaneOutcome::UnavailableProviderOptOut),
        "outcome must still be UnavailableProviderOptOut with monitoring off"
    );
    let emitted = sink.0.lock().unwrap().len();
    assert_eq!(emitted, 0,
        "no metrics must be emitted when monitoring is disabled; got {}", emitted);
}
