// codechi:test rit
//! NeuronKit self-report telemetry integration tests.
//!
//! Sections:
//!   §1 Disabled gate: no metric emitted when monitoring is OFF.
//!   §2 hybridRecall rerank math: math is identical regardless of monitoring.
//!   §3 DreamingDaemon cycle emissions: start + complete pair per run_cycle.
//!   §4 bradleyTerry emissions: bt_update + competitor_count per call.
//!   §5 Conformance: math output is identical with monitoring ON and OFF.
//!   §6 hybridRecall telemetry ts: recall samples carry epoch SECONDS
//!      derived from the epoch-MILLISECOND `now` (Swift parity).
//!
//! ISOLATION STRATEGY
//! These tests manipulate the global Intellectus singleton (enabled flag +
//! installed sink). Rust integration tests run in parallel by default.
//!
//! Captures use `serial::capture()`; disabled-path and monitoring-toggle tests
//! use the restoring `serial::exclusive()` guard. Both exclude shared emitters
//! and restore disabled + NoOpSink on drop, including panic unwinding.

use crate::serial;

use std::sync::{Arc, Mutex};

use uuid::Uuid;

use intellectus_lib::{Intellectus, StatSample, StatsSink};
use neuron_kit::{
    bradley_terry, PairwiseOutcome,
    DreamingDaemon, DreamingPolicy, DreamingProposalSink,
    DreamingSubstrateReader,
    ProposeFrameOut, RecallTraceItem, TunnelLink,
    rerank, DrawerRow, RecallFrameTuning,
};
use neuron_kit::hybrid_recall::hybrid_recall;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;

// MARK: - Helpers: capturing sink

/// Records every received StatSample. Thread-safe via Mutex.
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()) }
    }

    fn count(&self) -> usize {
        self.samples.lock().unwrap().len()
    }

    /// Count samples with the given metric name.
    fn count_named(&self, name: &str) -> usize {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .count()
    }

    /// Return the first sample with the given metric name.
    fn first_named(&self, name: &str) -> Option<StatSample> {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .find(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .cloned()
    }

    /// Return all samples with the given metric name.
    fn all_named(&self, name: &str) -> Vec<StatSample> {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .cloned()
            .collect()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// MARK: - Fake dreaming infrastructure

/// Drain-window fake reader. `window_batches` is a FIFO of per-call return
/// values: each call to `drain_dreaming_window` pops the front batch. When
/// exhausted, returns an empty Vec — drain-once semantics. Uses
/// `RefCell<VecDeque>` for interior mutability since the trait takes `&self`.
struct FakeReader {
    /// Each element is one drain call's return value.
    window_batches: std::cell::RefCell<std::collections::VecDeque<Vec<Vec<String>>>>,
}

impl FakeReader {
    /// No windows — zero drain results every call.
    fn empty() -> Self {
        Self { window_batches: Default::default() }
    }

    /// Single drain call returning `windows`.
    fn with_windows(windows: Vec<Vec<String>>) -> Self {
        let mut q = std::collections::VecDeque::new();
        q.push_back(windows);
        Self { window_batches: std::cell::RefCell::new(q) }
    }
}

impl DreamingSubstrateReader for FakeReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        vec![]
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        let mut q = self.window_batches.borrow_mut();
        q.pop_front().unwrap_or_default()
    }
    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        vec![]
    }
}

#[derive(Default)]
struct RecordingSink {
    proposals: Vec<ProposeFrameOut>,
}

impl DreamingProposalSink for RecordingSink {
    fn propose(&mut self, frame: ProposeFrameOut) {
        self.proposals.push(frame);
    }
    fn record_cycle_diary(&mut self, _entry: neuron_kit::dreaming_cycle::DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _cutoff_iso: &str) {}
}

// MARK: - Strongly-connected 3-competitor circular graph

/// A→B, B→C, C→A — every vertex reachable from every other.
/// Required for a finite Bradley-Terry MLE.
fn circular_outcomes() -> Vec<PairwiseOutcome> {
    vec![
        PairwiseOutcome::new("A", "B", 3),
        PairwiseOutcome::new("B", "C", 2),
        PairwiseOutcome::new("C", "A", 1),
    ]
}

/// Unwinding the capture guard leaves monitoring disabled and the capturing sink detached.
#[test]
fn capture_guard_restores_singleton_after_panic() {
    let sink = Arc::new(CapturingSink::new());
    let emit = || {
        intellectus_lib::report!(StatSample::metric(
            "neuronkit.test.capture_guard".to_string(),
            1.0,
            std::collections::HashMap::new(),
            1_000_000.0,
        ));
    };
    // Dependency emitters can share the process; count only this test's probe.
    let probe_count = || sink.count_named("neuronkit.test.capture_guard");
    let result = std::panic::catch_unwind(|| {
        let _guard = serial::capture(Arc::clone(&sink));
        emit();
        assert_eq!(probe_count(), 1, "setup: the installed sink must capture");
        panic!("exercise capture-guard unwinding");
    });

    // Reacquire only after unwinding, excluding other captures from these checks.
    let _guard = serial::exclusive();
    assert!(result.is_err(), "the capture scope must unwind");
    assert!(!Intellectus::is_enabled(), "drop must disable monitoring");
    emit();
    assert_eq!(probe_count(), 1, "disabled emission must not reach the sink");

    // Enabling bypasses the disabled gate, so this also proves sink detachment.
    Intellectus::set_enabled(true);
    emit();
    assert_eq!(probe_count(), 1, "drop must install NoOpSink");
}

// MARK: - §1 Disabled gate

/// With monitoring OFF, bradleyTerry must not emit any metrics.
#[test]
fn bradley_terry_emits_nothing_when_disabled() {
    let _guard = serial::exclusive();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let _ = bradley_terry(&circular_outcomes(), 1_000_000.0);

    assert_eq!(sink.count(), 0,
        "bradley_terry must not emit when monitoring is disabled");

    drop(_guard);
}

/// With monitoring OFF, algorithm result is correct (conformance preserved).
#[test]
fn bradley_terry_result_correct_when_disabled() {
    // Takes the exclusive guard because set_enabled(false) mutates the
    // process-wide Intellectus singleton that capturing tests rely on.
    let _guard = serial::exclusive();
    Intellectus::set_enabled(false);

    let scores = bradley_terry(&circular_outcomes(), 1_000_000.0).unwrap();
    // A wins most (3 wins) in the circular graph.
    assert_eq!(scores.len(), 3);
    assert_eq!(scores[0].competitor_id, "A",
        "A must rank first; got {:?}", scores.iter().map(|s| &s.competitor_id).collect::<Vec<_>>());

    drop(_guard);
}

// MARK: - §2 hybridRecall rerank math

/// rerank math output is identical regardless of monitoring state.
#[test]
fn rerank_math_identical_regardless_of_monitoring() {
    let _guard = serial::exclusive();
    let drawers: Vec<DrawerRow> = (0..5).map(|i| DrawerRow {
        id: format!("drawer-{i}"),
        content: format!("content item {i}"),
    }).collect();
    let tuning = RecallFrameTuning::default_tuning();

    Intellectus::set_enabled(false);
    let result_off = rerank(&drawers, &tuning, &[]);

    Intellectus::set_enabled(true);
    let result_on = rerank(&drawers, &tuning, &[]);

    let ids_off: Vec<_> = result_off.iter().map(|d| d.id.clone()).collect();
    let ids_on: Vec<_> = result_on.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids_off, ids_on,
        "rerank output must be identical regardless of monitoring state");

    drop(_guard);
}

// MARK: - §3 DreamingDaemon cycle emissions

/// One run_cycle call emits exactly two neuronkit.dream.cycle metrics:
/// one with status "start" and one with status "complete".
#[test]
fn run_cycle_emits_start_and_complete() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let reader = FakeReader::empty();
    let mut recording_sink = RecordingSink::default();
    // Injected now (epoch-seconds f64) — determinism contract: the daemon
    // never reads SystemTime; the caller supplies the timestamp.
    let _ = daemon.run_cycle(1_000_000.0, "test-cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut recording_sink);

    let cycle_metrics = sink.all_named("neuronkit.dream.cycle");
    assert_eq!(cycle_metrics.len(), 2,
        "run_cycle must emit exactly 2 neuronkit.dream.cycle metrics; got {}", cycle_metrics.len());

    let start_metric = cycle_metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("start")
        } else { false }
    });
    let complete_metric = cycle_metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
        } else { false }
    });

    assert!(start_metric.is_some(), "must emit a 'start' metric");
    assert!(complete_metric.is_some(), "must emit a 'complete' metric");

    if let Some(StatSample::Metric { tags, .. }) = complete_metric {
        assert_eq!(tags.get("drawers_touched").map(|v| v.as_str()), Some("0"),
            "with no observations, drawers_touched must be '0'");
        assert_eq!(tags.get("proposals").map(|v| v.as_str()), Some("0"),
            "with no observations, proposals must be '0'");
        assert_eq!(tags.get("dreamed_tunnels").map(|v| v.as_str()), Some("0"));
    }

    drop(_guard);
}

#[test]
fn alpha_complete_metric_counts_dreams_not_proposals() {
    let capture = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&capture));
    let reader = FakeReader::with_windows(vec![vec!["a".into(), "b".into()]]);
    let mut daemon = DreamingDaemon::new(DreamingPolicy {
        min_attempts: 1, min_confidence: 0.0, min_success_rate: 0.0,
        ..DreamingPolicy::default()
    });
    let mut sink = RecordingSink::default();
    let report = daemon.run_cycle(1_000_000.0, "cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut sink);
    assert_eq!(report.dreamed_tunnel_pairs.len(), 1);
    assert!(report.proposals_emitted.is_empty());
    let metrics = capture.all_named("neuronkit.dream.cycle");
    let complete = metrics.iter().find(|sample| matches!(sample,
        StatSample::Metric { tags, .. } if tags.get("status").map(String::as_str) == Some("complete")
    )).unwrap();
    if let StatSample::Metric { value, tags, .. } = complete {
        assert_eq!(*value, 0.0);
        assert_eq!(tags.get("proposals").map(String::as_str), Some("0"));
        assert_eq!(tags.get("dreamed_tunnels").map(String::as_str), Some("1"));
    } else { panic!("expected complete metric"); }
}

/// Two run_cycle calls emit exactly four neuronkit.dream.cycle metrics.
#[test]
fn two_run_cycle_calls_emit_four_metrics() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let reader = FakeReader::empty();
    let mut s = RecordingSink::default();
    let _ = daemon.run_cycle(1_000_000.0, "test-cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut s);
    let _ = daemon.run_cycle(1_030_000.0, "test-cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut s);

    assert_eq!(sink.all_named("neuronkit.dream.cycle").len(), 4,
        "two run_cycle calls must emit 4 neuronkit.dream.cycle metrics");

    drop(_guard);
}

/// When monitoring is disabled, run_cycle emits nothing.
#[test]
fn run_cycle_emits_nothing_when_disabled() {
    let _guard = serial::exclusive();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let reader = FakeReader::empty();
    let mut s = RecordingSink::default();
    let _ = daemon.run_cycle(1_000_000.0, "test-cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut s);

    assert_eq!(sink.count(), 0,
        "run_cycle must not emit when monitoring is disabled");

    drop(_guard);
}

/// The drawers_touched tag reflects the observation count.
#[test]
fn drawers_touched_tag_matches_observation_count() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    // 3 windows for (a,b) + 3 windows for (c,d) → 2 distinct pairs after drain.
    // min_attempts=3 (default); coRecallCount(a,b)=3 and coRecallCount(c,d)=3 clear the gate.
    // The drain produces 2 candidates → drawers_touched tag = "2".
    let windows = vec![
        vec!["a".to_string(), "b".to_string()],
        vec!["a".to_string(), "b".to_string()],
        vec!["a".to_string(), "b".to_string()],
        vec!["c".to_string(), "d".to_string()],
        vec!["c".to_string(), "d".to_string()],
        vec!["c".to_string(), "d".to_string()],
    ];
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let reader = FakeReader::with_windows(windows);
    let mut s = RecordingSink::default();
    let _ = daemon.run_cycle(1_000_000.0, "test-cycle", &reader, &neuron_kit::RecallTraceRewardSource, &mut s);

    let complete_metric = sink.all_named("neuronkit.dream.cycle").into_iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
        } else { false }
    });
    assert!(complete_metric.is_some(), "must emit a complete metric");
    if let Some(StatSample::Metric { tags, .. }) = complete_metric {
        assert_eq!(tags.get("drawers_touched").map(|v| v.as_str()), Some("2"),
            "drawers_touched must equal distinct-pair count; got {:?}", tags.get("drawers_touched"));
    }

    drop(_guard);
}

// MARK: - §4 bradleyTerry emissions

/// bradleyTerry emits bt_update and competitor_count when monitoring is on.
#[test]
fn bradley_terry_emits_both_metrics_when_enabled() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let _ = bradley_terry(&circular_outcomes(), 1_000_000.0);

    assert_eq!(sink.count_named("neuronkit.tournament.bt_update"), 1,
        "bradleyTerry must emit exactly 1 bt_update metric");
    assert_eq!(sink.count_named("neuronkit.tournament.competitor_count"), 1,
        "bradleyTerry must emit exactly 1 competitor_count metric");

    drop(_guard);
}

/// The competitor_count metric value matches the actual competitor count.
#[test]
fn competitor_count_metric_value_matches_actual() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let scores = bradley_terry(&circular_outcomes(), 1_000_000.0).unwrap();

    let sample = sink.first_named("neuronkit.tournament.competitor_count");
    if let Some(StatSample::Metric { value, .. }) = sample {
        assert_eq!(value, scores.len() as f64,
            "competitor_count metric value must equal actual score count");
    } else {
        panic!("no competitor_count metric emitted");
    }

    drop(_guard);
}

/// The bt_update tag carries the competitor_count string.
#[test]
fn bt_update_tag_carries_competitor_count() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    // Different 3-competitor circular set.
    let outcomes = vec![
        PairwiseOutcome::new("X", "Y", 2),
        PairwiseOutcome::new("Y", "Z", 2),
        PairwiseOutcome::new("Z", "X", 1),
    ];
    let _ = bradley_terry(&outcomes, 1_000_000.0);

    let sample = sink.first_named("neuronkit.tournament.bt_update");
    if let Some(StatSample::Metric { tags, .. }) = sample {
        assert_eq!(tags.get("competitor_count").map(|v| v.as_str()), Some("3"),
            "bt_update must tag competitor_count '3'; got {:?}", tags.get("competitor_count"));
    } else {
        panic!("no bt_update metric emitted");
    }

    drop(_guard);
}

/// Two bradleyTerry calls emit their own pairs of metrics.
#[test]
fn each_bradley_terry_call_emits_own_pair() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let _ = bradley_terry(&circular_outcomes(), 1_000_000.0);
    let _ = bradley_terry(&circular_outcomes(), 1_000_000.0);

    assert_eq!(sink.count_named("neuronkit.tournament.bt_update"), 2,
        "two calls must produce 2 bt_update metrics; got {}", sink.count_named("neuronkit.tournament.bt_update"));
    assert_eq!(sink.count_named("neuronkit.tournament.competitor_count"), 2,
        "two calls must produce 2 competitor_count metrics");

    drop(_guard);
}

// MARK: - §5 Conformance gate

/// bradleyTerry result is identical whether monitoring is ON or OFF.
#[test]
fn bradley_terry_result_identical_with_and_without_telemetry() {
    let _guard = serial::exclusive();

    // OFF path.
    Intellectus::set_enabled(false);
    let off_result = bradley_terry(&circular_outcomes(), 1_000_000.0).unwrap();

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let on_result = bradley_terry(&circular_outcomes(), 1_000_000.0).unwrap();

    // IDs and strengths must be bit-identical.
    let off_ids: Vec<_> = off_result.iter().map(|s| s.competitor_id.clone()).collect();
    let on_ids: Vec<_> = on_result.iter().map(|s| s.competitor_id.clone()).collect();
    assert_eq!(off_ids, on_ids,
        "rank order must be identical regardless of monitoring state");

    for (off, on) in off_result.iter().zip(on_result.iter()) {
        assert_eq!(off.strength, on.strength,
            "strength for {} must be identical regardless of monitoring state", off.competitor_id);
    }

    // ON path emitted metrics (proves the on-path was active).
    assert!(sink.count() > 0, "monitoring-on path must emit at least one metric");

    drop(_guard);
}

/// dreaming cycle report is identical regardless of monitoring.
#[test]
fn dreaming_cycle_report_identical_with_and_without_telemetry() {
    let _guard = serial::exclusive();
    // 3 windows for (ep-a, ep-b) → 1 distinct pair; coRecallCount=3 clears min_attempts=3.
    // Each daemon gets its own reader so drain-once state is independent.
    let make_windows = || vec![
        vec!["ep-a".to_string(), "ep-b".to_string()],
        vec!["ep-a".to_string(), "ep-b".to_string()],
        vec!["ep-a".to_string(), "ep-b".to_string()],
    ];

    // OFF path.
    Intellectus::set_enabled(false);
    let mut daemon_off = DreamingDaemon::new(DreamingPolicy::default());
    let reader_off = FakeReader::with_windows(make_windows());
    let mut sink_off = RecordingSink::default();
    let report_off = daemon_off.run_cycle(1_000_000.0, "test-cycle", &reader_off, &neuron_kit::RecallTraceRewardSource, &mut sink_off);

    // ON path.
    let capture_sink = Arc::new(CapturingSink::new());
    Intellectus::install(capture_sink.clone());
    Intellectus::set_enabled(true);
    let mut daemon_on = DreamingDaemon::new(DreamingPolicy::default());
    let reader_on = FakeReader::with_windows(make_windows());
    let mut sink_on = RecordingSink::default();
    let report_on = daemon_on.run_cycle(1_000_000.0, "test-cycle", &reader_on, &neuron_kit::RecallTraceRewardSource, &mut sink_on);

    // Cycle outcomes must be identical.
    assert_eq!(report_off.candidates_considered, report_on.candidates_considered);
    assert_eq!(report_off.proposals_emitted.len(), report_on.proposals_emitted.len());
    assert_eq!(report_off.suppressed_duplicates, report_on.suppressed_duplicates);
    assert_eq!(report_off.below_threshold, report_on.below_threshold);

    // ON path emitted metrics.
    assert!(capture_sink.count() > 0,
        "telemetry must emit when enabled during conformance test");

    drop(_guard);
}

// MARK: - §6 hybridRecall telemetry timestamp

/// Build an estate holding one drawer. Same shape as the in-crate GLK fixture
/// in `hybrid_recall.rs`, built from the public GLK and LocusKit surface.
fn one_drawer_estate() -> (EstateCoordinator, EstateHandle) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    let frame = CaptureFrame::new(
        "alpha concept",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "test",
        "no-embedding",
    );
    coord.capture(&handle, frame, 1000).expect("capture");
    (coord, handle)
}

/// `hybrid_recall` stamps its three `neuronkit.recall.*` samples with `ts` in
/// epoch SECONDS, derived from its `now`, which is epoch MILLISECONDS.
///
/// `now` is forwarded to the LocusKit recall verb, which formats it with
/// `format_iso8601(ms)`, so the unit of `now` is milliseconds. The telemetry
/// `ts` field is epoch seconds (`StatSample::Metric` contract). Swift parity:
/// the Swift port takes `now: Date` and stamps `ts: now.timeIntervalSince1970`,
/// so the same instant yields the same `ts` in both ports
/// (CallerTimeTelemetryTests.swift:150-161).
///
/// Vector: `now = 1_000_000_000` ms must stamp `1_000_000.0` s on each of the
/// three samples, with exactly one sample per metric name.
///
/// Each sample's `estate` tag is the estate UUID in the uppercase hyphenated form
/// that Swift's `uuidString` renders (36 characters, for example
/// `6BA7B810-9DAD-11D1-80B4-00C04FD430C8`). The expected value is built from
/// `handle.estate_uuid` with the `uuid` crate, then uppercased.
#[test]
fn hybrid_recall_stamps_recall_samples_in_epoch_seconds() {
    let _guard = serial::exclusive();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());

    let (coord, handle) = one_drawer_estate();
    let expected_estate = Uuid::from_bytes(handle.estate_uuid).to_string().to_uppercase();
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;

    // 1_000_000_000 ms == 1_000_000 s: epoch-ms in, epoch-s out.
    const NOW_MS: i64 = 1_000_000_000;
    Intellectus::set_enabled(true);
    let _ = hybrid_recall(&coord, &handle, frame, &RecallFrameTuning::default(), NOW_MS, &[])
        .expect("hybrid_recall");
    drop(_guard);

    for name in [
        "neuronkit.recall.latency_ms",
        "neuronkit.recall.candidate_count",
        "neuronkit.recall.result_count",
    ] {
        let samples = sink.all_named(name);
        assert_eq!(
            samples.len(),
            1,
            "{name} must be emitted exactly once; got {}",
            samples.len(),
        );
        match &samples[0] {
            StatSample::Metric { ts, tags, .. } => {
                assert_eq!(
                    *ts,
                    1_000_000.0,
                    "{name} ts must be epoch seconds (1_000_000.0 for now = 1_000_000_000 ms)",
                );
                assert_eq!(
                    tags.get("estate").map(String::as_str),
                    Some(expected_estate.as_str()),
                    "{name} estate tag must be the uppercase hyphenated estate UUID (36 characters)",
                );
            }
            _ => panic!("{name} was not a Metric sample"),
        }
    }
}
