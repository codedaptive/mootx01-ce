// codechi:test rit
use super::*;

// MARK: - §6-rust: storeError force-test via forced_float_error hook
//
// The forced_float_error field (cfg(test) only) simulates a vector store failure

/// §6-rust-force: forced store error produces StoreError outcome + store_error counter.
#[test]
fn float_lane_outcome_store_error_forced() {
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

    let corpus = make_corpus();
    // Install the forced error before the query.
    *corpus.forced_float_error.lock().unwrap() =
        Some("SyntheticStoreError: test-injected store failure".to_string());

    let sink = StdArc::new(VecSink::default());
    Intellectus::install(sink.clone() as StdArc<dyn StatsSink>);
    Intellectus::set_enabled(true);

    let outcome = corpus.float_nearest("store error force test", 5);

    // Must degrade to StoreError, not panic.
    assert!(
        matches!(outcome, FloatLaneOutcome::StoreError(_)),
        "forced hook must produce StoreError; got {:?}", outcome
    );
    // store_error counter must have moved exactly once.
    let ec = count_metric(&sink, "corpus.float_lane.store_error");
    assert_eq!(ec, 1,
        "corpus.float_lane.store_error must be emitted once; got {}", ec);
    // Dark and hit counters must NOT move.
    assert_eq!(count_metric(&sink, "corpus.float_lane.dark_provider"), 0);
    assert_eq!(count_metric(&sink, "corpus.float_lane.dark_no_rows"), 0);
    assert_eq!(count_metric(&sink, "corpus.float_lane.hit"), 0);
}

/// §6-rust-force monitoring off: store_error counter not emitted when monitoring disabled.
#[test]
fn float_lane_outcome_store_error_forced_monitoring_off() {
    use intellectus_lib::{StatSample, StatsSink};
    use std::sync::Arc as StdArc;

    #[derive(Default)]
    struct VecSink(std::sync::Mutex<Vec<StatSample>>);
    impl StatsSink for VecSink {
        fn receive(&self, s: StatSample) { self.0.lock().unwrap().push(s); }
    }

    let _telemetry = telemetry_lock();
    Intellectus::set_enabled(false);

    let corpus = make_corpus();
    *corpus.forced_float_error.lock().unwrap() =
        Some("SyntheticStoreError: monitoring off".to_string());

    let sink = StdArc::new(VecSink::default());
    Intellectus::install(sink.clone() as StdArc<dyn StatsSink>);

    let outcome = corpus.float_nearest("store error monitoring off", 5);

    assert!(
        matches!(outcome, FloatLaneOutcome::StoreError(_)),
        "outcome must still be StoreError with monitoring off"
    );
    let emitted = sink.0.lock().unwrap().len();
    assert_eq!(emitted, 0,
        "no metrics must be emitted when monitoring is disabled; got {}", emitted);
}

/// §6-rust-force hook consumed: forced error fires once only, second call is normal.
#[test]
fn float_lane_outcome_store_error_hook_consumed_on_first_call() {
    let _guard = shared_lock();

    let corpus = make_corpus();
    corpus
        .ingest(
            "Hook consumed after first call test fixture for Rust",
            "hook-consume-rust",
            NOW_MILLIS,
        )
        .expect("ingest must succeed");

    *corpus.forced_float_error.lock().unwrap() =
        Some("consumed hook".to_string());

    // First call: hook fires → StoreError.
    let first = corpus.float_nearest("hook test", 5);
    assert!(
        matches!(first, FloatLaneOutcome::StoreError(_)),
        "first call must be StoreError; got {:?}", first
    );

    // Second call: hook consumed → normal path (Hits or UnavailableNoFloatRows).
    let second = corpus.float_nearest("hook test", 5);
    assert!(
        !matches!(second, FloatLaneOutcome::StoreError(_)),
        "hook must not fire twice; second call got StoreError again"
    );
}
