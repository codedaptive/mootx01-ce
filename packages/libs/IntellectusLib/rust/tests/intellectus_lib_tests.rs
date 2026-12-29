// codechi:test zit
//! IntellectusLib conformance tests.
//!
//!   §1 Gating: disabled → argument expression never evaluated
//!   §2 Gating: enabled → sink receives exact sample
//!   §3 Fresh-holder default state
//!   §4 Thread safety — concurrent install and set_enabled
//!   §5 StatSample accessors
//!   §6 EventKind as_str values, equality, and case count
//!   §7 Performance gate — off-path cost
//!   §8 RecentWindowSink — bounded recent window, eviction, downstream forwarding
//!   §9 StatSample PartialEq — field-by-field equality for Metric and Event

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use intellectus_lib::{
    EventKind, IntellectusHolder, NoOpSink, StatSample, StatsSink, report,
    Intellectus,
};

/// Intellectus is process-global, while libtest runs tests in parallel.
static GLOBAL_INTELLECTUS: Mutex<()> = Mutex::new(());

/// Serialize tests that touch the process-global Intellectus, even after a panic.
fn lock_global() -> MutexGuard<'static, ()> {
    GLOBAL_INTELLECTUS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Restore global defaults before releasing the test lock, including on panic.
struct RestoreGlobalDefaults;

impl Drop for RestoreGlobalDefaults {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

// --- Helper: counting sink ---

/// Records every sample received. Thread-safe via Mutex.
struct CountingSink {
    received: Mutex<Vec<StatSample>>,
}

impl CountingSink {
    fn new() -> Self {
        CountingSink {
            received: Mutex::new(Vec::new()),
        }
    }

    fn count(&self) -> usize {
        self.received.lock().unwrap().len()
    }

    fn first_clone(&self) -> Option<StatSample> {
        self.received.lock().unwrap().first().cloned()
    }
}

impl StatsSink for CountingSink {
    fn receive(&self, sample: StatSample) {
        self.received.lock().unwrap().push(sample);
    }
}

// --- §1 Gating: disabled → closure never evaluated ---

#[test]
fn side_effect_counter_stays_zero_after_many_disabled_reports() {
    let holder = IntellectusHolder::new();
    let mut call_count = 0usize;

    for _ in 0..1_000 {
        holder.report(|| {
            call_count += 1;
            StatSample::metric("test.bulk".into(), call_count as f64,
                Default::default(), 0.0)
        });
    }
    assert_eq!(call_count, 0,
        "1000 disabled reports must never invoke the closure");
}

#[test]
fn report_macro_does_not_evaluate_expression_when_disabled() {
    let _lock = lock_global();
    let _restore = RestoreGlobalDefaults;
    let sink = Arc::new(CountingSink::new());
    // Use the global Intellectus singleton — reset its enabled flag first.
    Intellectus::set_enabled(false);
    // Install counting sink on the global for this test.
    Intellectus::install(Arc::clone(&sink) as Arc<dyn StatsSink>);

    let mut expr_hits = 0usize;
    report!({
        expr_hits += 1;
        StatSample::metric("test.macro.disabled".into(), 1.0,
            Default::default(), 0.0)
    });

    assert_eq!(expr_hits, 0);
    assert_eq!(sink.count(), 0);
}

#[test]
fn report_sample_is_noop_when_disabled() {
    let _lock = lock_global();
    let _restore = RestoreGlobalDefaults;
    Intellectus::set_enabled(false);
    let sink = Arc::new(CountingSink::new());
    Intellectus::install(sink.clone());

    Intellectus::report_sample(StatSample::metric(
        "test.direct.disabled".into(), 1.0, Default::default(), 0.0,
    ));

    assert_eq!(sink.count(), 0);
}

// --- §2 Gating: enabled → sink receives exact sample ---

#[test]
fn sink_receives_exact_metric_when_enabled() {
    let holder = IntellectusHolder::new();
    let sink = Arc::new(CountingSink::new());
    holder.install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    holder.set_enabled(true);

    let mut tags = HashMap::new();
    tags.insert("kit".to_string(), "LocusKit".to_string());

    holder.report(|| StatSample::metric(
        "locus.capture.latency_ms".into(),
        42.5,
        tags.clone(),
        1_000_000.0,
    ));

    assert_eq!(sink.count(), 1);
    if let Some(StatSample::Metric { name, value, tags: rtags, ts }) = sink.first_clone() {
        assert_eq!(name, "locus.capture.latency_ms");
        assert!((value - 42.5).abs() < f64::EPSILON);
        assert_eq!(rtags.get("kit").map(String::as_str), Some("LocusKit"));
        assert!((ts - 1_000_000.0).abs() < f64::EPSILON);
    } else {
        panic!("expected StatSample::Metric");
    }
}

#[test]
fn sink_receives_exact_event_when_enabled() {
    let holder = IntellectusHolder::new();
    let sink = Arc::new(CountingSink::new());
    holder.install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    holder.set_enabled(true);

    holder.report(|| StatSample::event(
        EventKind::Capture,
        7,
        "ABCD-1234".to_string(),
        "test-estate".to_string(),
        2_000_000.0,
    ));

    assert_eq!(sink.count(), 1);
    if let Some(StatSample::Event { kind, noun_type, row_id, estate, ts }) = sink.first_clone() {
        assert_eq!(kind, EventKind::Capture);
        assert_eq!(noun_type, 7);
        assert_eq!(row_id, "ABCD-1234");
        assert_eq!(estate, "test-estate");
        assert!((ts - 2_000_000.0).abs() < f64::EPSILON);
    } else {
        panic!("expected StatSample::Event");
    }
}

#[test]
fn closure_is_evaluated_when_enabled() {
    let holder = IntellectusHolder::new();
    let sink = Arc::new(CountingSink::new());
    holder.install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    holder.set_enabled(true);

    let mut closure_call_count = 0usize;
    holder.report(|| {
        closure_call_count += 1;
        StatSample::metric("test.closure.eval".into(), 1.0, Default::default(), 0.0)
    });

    assert_eq!(closure_call_count, 1,
        "payload closure MUST be evaluated exactly once when enabled");
    assert_eq!(sink.count(), 1);
}

#[test]
fn toggle_disabled_after_enabled_stops_emission() {
    let holder = IntellectusHolder::new();
    let sink = Arc::new(CountingSink::new());
    holder.install(Arc::clone(&sink) as Arc<dyn StatsSink>);
    holder.set_enabled(true);

    holder.report(|| StatSample::metric(
        "before.disable".into(), 1.0, Default::default(), 0.0));
    assert_eq!(sink.count(), 1);

    holder.set_enabled(false);
    let mut closure_hits = 0usize;
    holder.report(|| {
        closure_hits += 1;
        StatSample::metric("after.disable".into(), 2.0, Default::default(), 0.0)
    });

    assert_eq!(closure_hits, 0, "closure must not run after disable");
    assert_eq!(sink.count(), 1, "sink count must not increment after disable");
}

// --- §3 Fresh-holder default state ---

#[test]
fn fresh_holder_is_disabled_and_skips_evaluation() {
    // A fresh holder starts disabled, and a report on it must not evaluate
    // its closure.
    let holder = IntellectusHolder::new();
    assert!(!holder.is_enabled(), "fresh holder must start disabled");
    let mut evaluated = 0usize;
    holder.report(|| {
        evaluated += 1;
        StatSample::metric("default.noop".into(), 1.0, Default::default(), 0.0)
    });
    assert_eq!(evaluated, 0, "report on a fresh holder must not evaluate its closure");
}

// --- §4 Thread safety ---

#[test]
fn intellectus_holder_is_send_and_sync() {
    // Compile-time Send + Sync guarantee: fails to build if a field is not thread-safe.
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<IntellectusHolder>();
}

#[test]
fn concurrent_install_and_set_enabled_do_not_crash_or_race() {
    use std::thread;
    let holder = Arc::new(IntellectusHolder::new());
    let sink = Arc::new(CountingSink::new());
    let mut handles = Vec::new();

    for i in 0..16 {
        let h = Arc::clone(&holder);
        let s = Arc::clone(&sink);
        let handle = thread::spawn(move || {
            for _ in 0..100 {
                if i % 2 == 0 {
                    h.install(Arc::clone(&s) as Arc<dyn StatsSink>);
                } else {
                    h.set_enabled(i % 4 == 1);
                }
                h.report(|| StatSample::metric(
                    "stress.metric".into(),
                    i as f64,
                    Default::default(),
                    0.0,
                ));
            }
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().expect("thread panicked");
    }
    // No assertion on an exact count — the test is "did not panic or deadlock."
    // The count is only bounded: a racing set_enabled(false) can drop reports,
    // and 16 threads x 100 reports can deliver at most 1600 samples.
    assert!(sink.count() <= 1600, "16 threads x 100 reports can deliver at most 1600 samples");
}

// --- §5 StatSample accessors ---

#[test]
fn metric_ts_accessor_returns_correct_value() {
    let s = StatSample::metric("ts.test".into(), 0.0, Default::default(), 999.0);
    assert!((s.ts() - 999.0).abs() < f64::EPSILON);
}

#[test]
fn event_ts_accessor_returns_correct_value() {
    let s = StatSample::event(
        EventKind::Think, 0, "x".into(), "e".into(), 42.0);
    assert!((s.ts() - 42.0).abs() < f64::EPSILON);
}

#[test]
fn metric_with_empty_tags_is_valid() {
    let s = StatSample::metric(
        "empty.tags".into(), 0.0, HashMap::new(), 0.0);
    if let StatSample::Metric { tags, .. } = s {
        assert!(tags.is_empty());
    } else {
        panic!("expected Metric");
    }
}

#[test]
fn metric_with_populated_tags_is_valid() {
    let mut tags = HashMap::new();
    tags.insert("a".to_string(), "1".to_string());
    tags.insert("b".to_string(), "2".to_string());
    let s = StatSample::metric("tagged".into(), 1.0, tags, 0.0);
    if let StatSample::Metric { tags, .. } = s {
        assert_eq!(tags.len(), 2);
        assert_eq!(tags.get("a").map(String::as_str), Some("1"));
        assert_eq!(tags.get("b").map(String::as_str), Some("2"));
    } else {
        panic!("expected Metric");
    }
}

// --- §6 EventKind ---

#[test]
fn event_kind_as_str_matches_swift_raw_values() {
    // These tags are the values ObserverSink persists (SPEC §4.3), so the Swift
    // rawValue and the Rust as_str() must both stay exactly "capture" / "think".
    assert_eq!(EventKind::Capture.as_str(), "capture");
    assert_eq!(EventKind::Think.as_str(), "think");
}

#[test]
fn event_kind_equality() {
    assert_eq!(EventKind::Capture, EventKind::Capture);
    assert_eq!(EventKind::Think, EventKind::Think);
    assert_ne!(EventKind::Capture, EventKind::Think);
}

#[test]
fn event_kind_case_count() {
    // Parity with the Swift eventKindCaseCount test (IntellectusLibTests.swift),
    // which asserts EventKind.allCases.count == 2. Guards:
    // - variant_index has NO wildcard arm, so adding a variant to EventKind is a
    //   compile error (E0004 non-exhaustive match).
    // - Removing a variant is a compile error: its name is gone from variant_index
    //   and ALL.
    // - ALL is an unsized slice, so the len assertion checks the list at runtime.
    //   Adding a variant to ALL without editing the 2 fails it; the 2 is the one
    //   place the count is edited, as in Swift's allCases.count == 2.
    // - A duplicated or reordered entry in ALL fails the index loop.
    fn variant_index(kind: &EventKind) -> usize {
        match kind {
            EventKind::Capture => 0,
            EventKind::Think => 1,
        }
    }
    const ALL: &[EventKind] = &[EventKind::Capture, EventKind::Think];
    assert_eq!(ALL.len(), 2, "EventKind must have exactly 2 cases");
    for (expected, kind) in ALL.iter().enumerate() {
        assert_eq!(variant_index(kind), expected);
    }
}

// --- §7 Performance gate ---

#[test]
fn disabled_report_throughput() {
    let holder = IntellectusHolder::new();
    // Monitoring disabled — the default.

    let start = std::time::Instant::now();
    for i in 0..10_000usize {
        holder.report(|| StatSample::metric(
            "perf.gate".into(),
            i as f64,
            Default::default(),
            0.0,
        ));
    }
    let elapsed = start.elapsed();

    // 10 ms is a generous budget for 10 000 disabled reports.
    // Each should be sub-microsecond; this gate catches gross regressions.
    assert!(
        elapsed.as_millis() < 10,
        "10 000 disabled reports took {} ms — expected < 10 ms",
        elapsed.as_millis()
    );
}

// --- §8 RecentWindowSink — bounded recent window ---
//
// SPEC §8: RecentWindowSink.

use intellectus_lib::RecentWindowSink;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A sink that just counts every receive — for forward-sink fidelity tests.
struct CounterSink {
    n: AtomicUsize,
}
impl CounterSink {
    fn new() -> Self {
        CounterSink { n: AtomicUsize::new(0) }
    }
    fn count(&self) -> usize {
        self.n.load(Ordering::SeqCst)
    }
}
impl StatsSink for CounterSink {
    fn receive(&self, _sample: StatSample) {
        self.n.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn window_records_and_snapshots_oldest_first() {
    let window = RecentWindowSink::new(4, None);
    window.receive(StatSample::metric("a".into(), 1.0, HashMap::new(), 1.0));
    window.receive(StatSample::metric("b".into(), 2.0, HashMap::new(), 2.0));
    assert_eq!(window.count(), 2);
    assert_eq!(window.total_received(), 2);
    let snap = window.snapshot();
    assert_eq!(snap.len(), 2);
    assert_eq!(snap[0].ts(), 1.0);
    assert_eq!(snap[1].ts(), 2.0);
}

#[test]
fn bounded_window_evicts_oldest_on_overflow() {
    let window = RecentWindowSink::new(3, None);
    // Push 5 into a 3-slot window: 0 and 1 must be evicted.
    for i in 0..5 {
        window.receive(StatSample::metric("m".into(), i as f64, HashMap::new(), i as f64));
    }
    // Bound holds: never more than capacity retained.
    assert_eq!(window.count(), 3);
    // total_received counts every sample, ignoring eviction.
    assert_eq!(window.total_received(), 5);
    let snap = window.snapshot();
    assert_eq!(snap.len(), 3);
    assert_eq!(snap.first().unwrap().ts(), 2.0); // oldest retained
    assert_eq!(snap.last().unwrap().ts(), 4.0);  // newest
}

#[test]
fn capacity_clamps_to_one() {
    let window = RecentWindowSink::new(0, None);
    assert_eq!(window.capacity(), 1);
    window.receive(StatSample::metric("x".into(), 1.0, HashMap::new(), 1.0));
    window.receive(StatSample::metric("y".into(), 2.0, HashMap::new(), 2.0));
    assert_eq!(window.count(), 1);
    assert_eq!(window.snapshot().first().unwrap().ts(), 2.0);
}

#[test]
fn forward_sink_receives_every_sample() {
    let downstream = Arc::new(CounterSink::new());
    let window = RecentWindowSink::new(2, Some(downstream.clone()));
    // Overflow the window — the forward sink still sees ALL samples.
    for i in 0..5 {
        window.receive(StatSample::metric("f".into(), i as f64, HashMap::new(), i as f64));
    }
    assert_eq!(window.count(), 2);          // bounded
    assert_eq!(downstream.count(), 5);      // all forwarded
}

#[test]
fn empty_window_is_empty() {
    let window = RecentWindowSink::new(8, None);
    assert_eq!(window.count(), 0);
    assert_eq!(window.total_received(), 0);
    assert!(window.snapshot().is_empty());
}

#[test]
fn window_via_gate_enabled_records_disabled_does_not() {
    let _lock = lock_global();
    let _restore = RestoreGlobalDefaults;
    // Drive the process-global Intellectus under the lock to isolate gate state.
    let window = Arc::new(RecentWindowSink::new(16, None));
    Intellectus::install(window.clone());

    // Gate off: no sample recorded.
    Intellectus::set_enabled(false);
    assert!(!Intellectus::is_enabled());
    report!(StatSample::metric("off".into(), 1.0, HashMap::new(), 0.0));
    assert_eq!(window.count(), 0);

    // Gate on: sample recorded.
    Intellectus::set_enabled(true);
    assert!(Intellectus::is_enabled());
    report!(StatSample::metric("on".into(), 1.0, HashMap::new(), 1.0));
    assert_eq!(window.count(), 1);
    assert_eq!(window.snapshot().first().unwrap().ts(), 1.0);
}

#[test]
fn concurrent_receive_is_bounded() {
    let window = Arc::new(RecentWindowSink::new(32, None));
    let mut handles = Vec::new();
    for t in 0..8 {
        let w = window.clone();
        handles.push(std::thread::spawn(move || {
            for i in 0..100 {
                w.receive(StatSample::metric(
                    "c".into(), (t * 100 + i) as f64, HashMap::new(), 0.0));
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(window.count(), 32);          // bound holds under concurrency
    assert_eq!(window.total_received(), 800);
}

// --- §9 StatSample PartialEq (SPEC § 7, StatSample value-equality rows) ---
//
// StatSample derives PartialEq but not Eq: the f64 fields (value, ts) would
// make reflexive equality unsound for NaN. Every vector below uses finite
// values only. Equality is field-by-field: a difference in any single field
// must make two samples unequal, and variants never compare equal to each
// other.

/// A one-entry tag map, so each test varies exactly one field at a time.
fn single_tag(k: &str, v: &str) -> HashMap<String, String> {
    let mut tags = HashMap::new();
    tags.insert(k.to_string(), v.to_string());
    tags
}

#[test]
fn stat_sample_metric_equal_when_all_fields_match() {
    let a = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let b = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    assert_eq!(a, b);
}

#[test]
fn stat_sample_metric_ne_when_only_value_differs() {
    let a = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let b = StatSample::metric("a.b".into(), 2.5, single_tag("k", "v"), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_metric_ne_when_only_tags_differ() {
    let a = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let b = StatSample::metric("a.b".into(), 1.5, single_tag("k", "w"), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_metric_ne_when_only_name_differs() {
    let a = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let b = StatSample::metric("a.c".into(), 1.5, single_tag("k", "v"), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_metric_ne_when_only_ts_differs() {
    let a = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let b = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 11.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_metric_tag_insertion_order_does_not_affect_equality() {
    // The same three pairs inserted in two different orders. Tag maps are
    // compared by content, so the iteration order of the HashMap must not
    // leak into StatSample equality.
    let mut tags_abc = HashMap::new();
    tags_abc.insert("a".to_string(), "1".to_string());
    tags_abc.insert("b".to_string(), "2".to_string());
    tags_abc.insert("c".to_string(), "3".to_string());

    let mut tags_cab = HashMap::new();
    tags_cab.insert("c".to_string(), "3".to_string());
    tags_cab.insert("a".to_string(), "1".to_string());
    tags_cab.insert("b".to_string(), "2".to_string());

    let a = StatSample::metric("ord.test".into(), 1.0, tags_abc, 1.0);
    let b = StatSample::metric("ord.test".into(), 1.0, tags_cab, 1.0);
    assert_eq!(a, b);
}

#[test]
fn stat_sample_event_equal_when_all_fields_match() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    assert_eq!(a, b);
}

#[test]
fn stat_sample_event_ne_when_only_kind_differs() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Think, 3, "row-1".into(), "est".into(), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_event_ne_when_only_noun_type_differs() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Capture, 4, "row-1".into(), "est".into(), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_event_ne_when_only_row_id_differs() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Capture, 3, "row-2".into(), "est".into(), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_event_ne_when_only_estate_differs() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est-b".into(), 10.0);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_event_ne_when_only_ts_differs() {
    let a = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    let b = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.5);
    assert_ne!(a, b);
}

#[test]
fn stat_sample_metric_ne_event_with_same_ts() {
    // Different variants never compare equal, even when every shared
    // timestamp matches.
    let metric = StatSample::metric("a.b".into(), 1.5, single_tag("k", "v"), 10.0);
    let event = StatSample::event(EventKind::Capture, 3, "row-1".into(), "est".into(), 10.0);
    assert_ne!(metric, event);
}
