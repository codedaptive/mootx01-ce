// codechi:test rit
//! Dream-cycle metric parity with Swift `DreamingDaemon`.
//!
//! Both ports report `neuronkit.dream.*` metrics through Intellectus at the
//! growth, retrain and graph-maintenance outcomes covered here. Each test
//! drives a Rust seam and checks dream metrics against the Swift twins.
//!
//! The outcome tests pin successful, degraded and BETA HNSW failure telemetry.
//! Guard tests pin silence below the growth trigger and after completed
//! scoped-basis maintenance, matching the Swift emission gates.
//!
//! Growth and retrain seams distinguish `Ok(false)` (degraded) from `Err`
//! (error), as Swift distinguishes false from throw. HNSW maintenance retains
//! its bool contract: false maps to the error metric, not a degraded outcome.
//!
//! Production placement. ALPHA's growth check runs through `check_corpus_growth`
//! (`autonomic_governor/autonomic_governor_impl.rs`), and BETA runs through `run_beta_cycle_with_hnsw`.
//! THETA does not run through the seam functions below. The governor runs its
//! own drift gate (`theta_retrain_warranted`) and its own retrain inline, and it
//! never calls `run_theta_cycle_with_hook`.
//! The THETA tests here pin the seam functions only. They do not pin the
//! governor's THETA behaviour, and this file does not test `theta_retrain_skipped`.
//!
//! Error-metric test names are the snake_case of the Swift names in
//! `DreamingErrorMetricTests.swift`; the hm2 and hm3 tests twin
//! `HNSWDreamingTests.swift`. Two of the error-metric tests have no Rust
//! twin. `thetaScopedBasisThrowReportsScopedBasisErrorOnce` has none because the
//! governor runs the THETA scoped-basis pass inline and no seam takes a probe
//! there. `thetaVocabAnchorThrowIsSilentAndRetrains` has none because the
//! governor's THETA drift read is a checked `i64::try_from`, so Rust has no
//! throwing read to inject.
//!
//! The `cycle` tag is the daemon's private counter, which these tests cannot
//! read. They check only that its value is a decimal integer.
//!
//! Each test captures its dream metrics under `serial::capture()`, drops the guard
//! to restore the process-global Intellectus singleton, then asserts on the
//! collected metrics.

use crate::serial;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use intellectus_lib::{StatSample, StatsSink};
use neuron_kit::dreaming_cycle::{
    CorpusGrowthProbe, DreamingError, DreamingDaemon, DreamingDiaryEntry, DreamingPolicy,
    DreamingProposalSink, DreamingSubstrateReader, InMemoryCorpusGrowthProbe,
    InMemoryThetaBasisRetrainHook, ProposeFrameOut, RecallTraceItem, TunnelLink,
};
use neuron_kit::hnsw_graph_maintenance::InMemoryHNSWGraphMaintenance;

/// Injected cycle timestamp (epoch seconds). Every dream metric must carry it as `ts`.
const T0: f64 = 1_700_000_000.0;

// ─── Intellectus capture ────────────────────────────────────────────────────

/// Records every sample it receives.
#[derive(Default)]
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// One `neuronkit.dream.*` metric pulled out of a captured sample.
#[derive(Clone, Debug)]
struct DreamMetric {
    name: String,
    value: f64,
    tags: HashMap<String, String>,
    ts: f64,
}

/// Every `neuronkit.dream.*` metric captured so far, in emission order.
fn dream_metrics(sink: &CapturingSink) -> Vec<DreamMetric> {
    sink.samples
        .lock()
        .unwrap()
        .iter()
        .filter_map(|s| match s {
            StatSample::Metric { name, value, tags, ts } if name.starts_with("neuronkit.dream.") => {
                Some(DreamMetric {
                    name: name.clone(),
                    value: *value,
                    tags: tags.clone(),
                    ts: *ts,
                })
            }
            _ => None,
        })
        .collect()
}

/// Metric names in emission order, for failure messages and ordering checks.
fn names(metrics: &[DreamMetric]) -> Vec<&str> {
    metrics.iter().map(|m| m.name.as_str()).collect()
}

/// Every captured metric with `name`.
fn named<'a>(metrics: &'a [DreamMetric], name: &str) -> Vec<&'a DreamMetric> {
    metrics.iter().filter(|m| m.name == name).collect()
}

/// The single metric with `name`. Panics, listing every dream metric seen, if it
/// is absent or emitted more than once.
fn the_one<'a>(metrics: &'a [DreamMetric], name: &str) -> &'a DreamMetric {
    let found = named(metrics, name);
    assert_eq!(
        found.len(),
        1,
        "expected exactly one {name}; dream metrics seen: {:?}",
        names(metrics)
    );
    found[0]
}

/// Asserts that no metric with `name` was emitted.
fn assert_absent(metrics: &[DreamMetric], name: &str) {
    assert!(
        named(metrics, name).is_empty(),
        "{name} must not be emitted here; dream metrics seen: {:?}",
        names(metrics)
    );
}

/// Asserts the tag key set is exactly `expected`, with no extra or missing keys.
fn assert_tag_keys(m: &DreamMetric, expected: &[&str]) {
    let mut got: Vec<&str> = m.tags.keys().map(String::as_str).collect();
    got.sort_unstable();
    let mut want: Vec<&str> = expected.to_vec();
    want.sort_unstable();
    assert_eq!(got, want, "tag key set of {}", m.name);
}

/// Asserts one tag has the given value.
fn assert_tag(m: &DreamMetric, key: &str, value: &str) {
    assert_eq!(
        m.tags.get(key).map(String::as_str),
        Some(value),
        "tag {key} of {}",
        m.name
    );
}

/// Asserts the `cycle` tag is a decimal integer. The daemon's counter is private,
/// so its value is not pinned.
fn assert_cycle_tag(m: &DreamMetric) {
    let raw = m
        .tags
        .get("cycle")
        .unwrap_or_else(|| panic!("{} has no cycle tag", m.name));
    assert!(
        raw.parse::<u64>().is_ok(),
        "{} cycle tag must be a decimal integer, got {raw}",
        m.name
    );
}

/// Asserts the shape of a `*_error` metric: value 1.0, tags exactly `cycle` and
/// `error`, a non-empty `error` text, and `ts` equal to the caller's `now`.
fn assert_error_metric(m: &DreamMetric, now: f64) {
    assert_eq!(m.value, 1.0, "{} value", m.name);
    assert_tag_keys(m, &["cycle", "error"]);
    assert_cycle_tag(m);
    let error = m.tags.get("error").expect("error tag is present by assert_tag_keys");
    assert!(!error.is_empty(), "{} error tag must carry the failure text", m.name);
    assert_eq!(m.ts, now, "{} ts must be the caller's now", m.name);
}

// ─── Fixtures ───────────────────────────────────────────────────────────────

/// Reader with no traces, windows or tunnels. Satisfies the THETA generic bound.
struct EmptyReader;

impl DreamingSubstrateReader for EmptyReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        vec![]
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        vec![]
    }
    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        vec![]
    }
}

/// Reader with two distinct used recall targets for consolidation.
struct UsedTraceReader;

impl DreamingSubstrateReader for UsedTraceReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        vec![
            RecallTraceItem { target: "a".into(), used: true },
            RecallTraceItem { target: "b".into(), used: true },
        ]
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> { vec![] }
    fn existing_tunnels(&self) -> Vec<TunnelLink> { vec![] }
}

/// Proposal sink that discards everything. Satisfies the THETA generic bound.
struct QuietProposals;

impl DreamingProposalSink for QuietProposals {
    fn propose(&mut self, _: ProposeFrameOut) {}
    fn record_cycle_diary(&mut self, _: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _: &str) {}
}

/// Scoped-basis probe with a fixed completion outcome. Vocabulary is held at 10,
/// so the growth gate never fires and only the scoped-basis path runs.
struct ScopedProbe {
    completed: bool,
}

impl CorpusGrowthProbe for ScopedProbe {
    fn maintain_scoped_basis(&mut self, _now_epoch_secs: f64) -> Result<bool, DreamingError> {
        Ok(self.completed)
    }
    fn vocab_anchor(&self) -> Result<i64, DreamingError> {
        Ok(10)
    }
    fn reindex(&mut self, _now_epoch_secs: f64) -> Result<bool, DreamingError> {
        Ok(true)
    }
}

/// Daemon whose growth trigger is `max(5, ceil(0 * baseline))`, so a delta of 5
/// or more fires the ALPHA gate.
fn low_threshold_daemon() -> DreamingDaemon {
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    daemon.set_reindex_vocab_growth_floor(5);
    daemon.set_reindex_vocab_growth_fraction(0.0);
    daemon
}

#[test]
fn alpha_reindex_throw_reports_auto_reindex_error_once() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    daemon.check_corpus_growth(T0, &mut probe);
    probe.vocab = 16;
    probe.error_on_reindex = true;
    daemon.check_corpus_growth(T0 + 60.0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);
    assert_error_metric(the_one(&metrics, "neuronkit.dream.auto_reindex_error"), T0 + 60.0);
    assert_absent(&metrics, "neuronkit.dream.auto_reindex_degraded");
}

#[test]
fn theta_retrain_throw_reports_theta_retrain_error_once() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut hook = InMemoryThetaBasisRetrainHook::failing();
    daemon.run_theta_cycle_with_hook(T0, &EmptyReader, &mut QuietProposals, Some(&mut hook));
    let metrics = dream_metrics(&sink);
    drop(_guard);
    assert_error_metric(the_one(&metrics, "neuronkit.dream.theta_retrain_error"), T0);
    assert_absent(&metrics, "neuronkit.dream.theta_retrain_degraded");
}

// ─── ALPHA: growth gate (check_corpus_growth, production via the governor) ──

/// When the growth gate fires, Swift reports `auto_reindex` with the delta as the
/// value and the live vocabulary, delta and trigger as tags. The delta here is 6
/// (16 - 10) and the trigger is 5.
#[test]
fn auto_reindex_emits_delta_live_vocab_and_trigger_when_gate_fires() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    daemon.check_corpus_growth(T0, &mut probe);
    probe.vocab = 16;
    daemon.check_corpus_growth(T0 + 60.0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert_eq!(probe.reindex_calls.len(), 1, "setup: the gate must fire one retrain");
    let m = the_one(&metrics, "neuronkit.dream.auto_reindex");
    assert_eq!(m.value, 6.0, "value is the delta");
    assert_tag_keys(m, &["cycle", "live_vocab", "since_last_reindex", "trigger"]);
    assert_tag(m, "live_vocab", "16");
    assert_tag(m, "since_last_reindex", "6");
    assert_tag(m, "trigger", "5");
    assert_cycle_tag(m);
    assert_eq!(m.ts, T0 + 60.0, "ts is the caller's now");
}

/// A failed retrain is reported as `auto_reindex_degraded` with the delta as the
/// value and tags `cycle` and `live_vocab`. The baseline stays at 10 after the
/// failure, so the same growth fires again on the next check.
#[test]
fn auto_reindex_degraded_emits_on_failed_retrain_and_keeps_baseline() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    probe.degraded_on_reindex = true;
    daemon.check_corpus_growth(T0, &mut probe);
    probe.vocab = 16;
    daemon.check_corpus_growth(T0 + 60.0, &mut probe);
    daemon.check_corpus_growth(T0 + 120.0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);

    let fired = named(&metrics, "neuronkit.dream.auto_reindex");
    assert_eq!(
        fired.len(),
        2,
        "a failed retrain must not advance the baseline, so both checks fire; seen: {:?}",
        names(&metrics)
    );
    let degraded = named(&metrics, "neuronkit.dream.auto_reindex_degraded");
    assert_eq!(degraded.len(), 2, "one degraded metric per failed retrain; seen: {:?}", names(&metrics));
    for m in &degraded {
        assert_eq!(m.value, 6.0, "value is the delta");
        assert_tag_keys(m, &["cycle", "live_vocab"]);
        assert_tag(m, "live_vocab", "16");
        assert_cycle_tag(m);
    }
    assert_eq!(degraded[0].ts, T0 + 60.0, "first degraded ts is the caller's now");
    assert_eq!(degraded[1].ts, T0 + 120.0, "second degraded ts is the caller's now");
}

/// Guard: growth below the trigger emits neither `auto_reindex` nor
/// `auto_reindex_degraded`, matching Swift's growth gate. Emission stays
/// below the trigger comparison.
#[test]
fn auto_reindex_is_silent_below_trigger() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe::new(10);
    daemon.check_corpus_growth(T0, &mut probe);
    probe.vocab = 14;
    daemon.check_corpus_growth(T0 + 60.0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert!(probe.reindex_calls.is_empty(), "setup: delta 4 is below the trigger of 5");
    assert_absent(&metrics, "neuronkit.dream.auto_reindex");
    assert_absent(&metrics, "neuronkit.dream.auto_reindex_degraded");
}

/// Scoped-basis maintenance that returns incomplete is reported as
/// `scoped_basis_degraded`, value 1.0, tag `cycle` only.
#[test]
fn scoped_basis_degraded_emits_when_scoped_maintenance_is_incomplete() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut probe = ScopedProbe { completed: false };
    daemon.check_corpus_growth(T0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);

    let m = the_one(&metrics, "neuronkit.dream.scoped_basis_degraded");
    assert_eq!(m.value, 1.0);
    assert_tag_keys(m, &["cycle"]);
    assert_cycle_tag(m);
    assert_eq!(m.ts, T0, "ts is the caller's now");
}

/// Guard: completed scoped maintenance emits no scoped-basis metric.
#[test]
fn scoped_basis_is_silent_when_maintenance_completes() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut probe = ScopedProbe { completed: true };
    daemon.check_corpus_growth(T0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert_absent(&metrics, "neuronkit.dream.scoped_basis_degraded");
    assert_absent(&metrics, "neuronkit.dream.scoped_basis_error");
}

// ─── THETA: retrain seam (run_theta_cycle_with_hook) ────────────────────────
//
// These pin the seam only. The production THETA path is the governor (see the
// module doc), so passing these tests does not establish production parity.

/// A successful retrain is reported as `theta_retrain` with value 1.0 and tags
/// `status=ok` and `cycle`.
#[test]
fn theta_retrain_emits_status_ok_when_hook_succeeds() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hook = InMemoryThetaBasisRetrainHook::new();
    let _ = daemon.run_theta_cycle_with_hook(T0, &EmptyReader, &mut QuietProposals, Some(&mut hook));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert_eq!(hook.retrain_calls, vec![T0], "setup: the hook must run once at now");
    let m = the_one(&metrics, "neuronkit.dream.theta_retrain");
    assert_eq!(m.value, 1.0);
    assert_tag_keys(m, &["status", "cycle"]);
    assert_tag(m, "status", "ok");
    assert_cycle_tag(m);
    assert_eq!(m.ts, T0, "ts is the caller's now");
    assert_absent(&metrics, "neuronkit.dream.theta_retrain_degraded");
}

/// A `false` from the retrain hook is reported as `theta_retrain_degraded` with
/// tags `status=degraded` and `cycle`, and `theta_retrain` is not emitted.
#[test]
fn theta_retrain_degraded_emits_status_degraded_when_hook_returns_false() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hook = InMemoryThetaBasisRetrainHook::degraded();
    let _ = daemon.run_theta_cycle_with_hook(T0, &EmptyReader, &mut QuietProposals, Some(&mut hook));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    let m = the_one(&metrics, "neuronkit.dream.theta_retrain_degraded");
    assert_eq!(m.value, 1.0);
    assert_tag_keys(m, &["status", "cycle"]);
    assert_tag(m, "status", "degraded");
    assert_cycle_tag(m);
    assert_eq!(m.ts, T0, "ts is the caller's now");
    assert_absent(&metrics, "neuronkit.dream.theta_retrain");
}

/// Swift twin `hm2_thetaConsolidationPathMakesNoSeamCall`; no seam call is structural because the function takes no maintenance handle.
#[test]
fn hm2_theta_consolidation_path_makes_no_seam_call() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hook = InMemoryThetaBasisRetrainHook::new();
    let report = daemon.run_theta_cycle_with_hook(T0, &UsedTraceReader, &mut QuietProposals, Some(&mut hook));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert!(report.is_some());
    the_one(&metrics, "neuronkit.dream.theta_retrain");
    assert_absent(&metrics, "neuronkit.dream.hnsw_rebuild");
    assert_absent(&metrics, "neuronkit.dream.hnsw_rebuild_error");
}

/// Swift twin `hm3_thetaNoDataPathMakesNoSeamCall`; no seam call is structural because the function takes no maintenance handle.
#[test]
fn hm3_theta_no_data_path_makes_no_seam_call() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hook = InMemoryThetaBasisRetrainHook::new();
    let report = daemon.run_theta_cycle_with_hook(T0, &EmptyReader, &mut QuietProposals, Some(&mut hook));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert!(report.is_none());
    the_one(&metrics, "neuronkit.dream.theta_retrain");
    assert_absent(&metrics, "neuronkit.dream.hnsw_rebuild");
    assert_absent(&metrics, "neuronkit.dream.hnsw_rebuild_error");
}

// ─── BETA: compact and reclaim seam (run_beta_cycle_with_hnsw) ──────────────

/// After a successful BETA cycle, Swift reports `hnsw_compact` and then
/// `hnsw_reclaim`, each with value 1.0 and tags `status=ok` and `cycle`.
#[test]
fn beta_compact_and_reclaim_emit_status_ok_in_swift_order() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::new();
    let _ = daemon.run_beta_cycle_with_hnsw(T0, Some(&mut hnsw));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert_eq!(hnsw.compact_calls, vec![T0], "setup: compaction must run once at now");
    assert_eq!(hnsw.reclaim_calls, vec![T0], "setup: reclaim must run once at now");
    for name in ["neuronkit.dream.hnsw_compact", "neuronkit.dream.hnsw_reclaim"] {
        let m = the_one(&metrics, name);
        assert_eq!(m.value, 1.0, "{name} value");
        assert_tag_keys(m, &["status", "cycle"]);
        assert_tag(m, "status", "ok");
        assert_cycle_tag(m);
        assert_eq!(m.ts, T0, "{name} ts is the caller's now");
    }
    let order: Vec<&str> = names(&metrics)
        .into_iter()
        .filter(|n| *n == "neuronkit.dream.hnsw_compact" || *n == "neuronkit.dream.hnsw_reclaim")
        .collect();
    assert_eq!(
        order,
        vec!["neuronkit.dream.hnsw_compact", "neuronkit.dream.hnsw_reclaim"],
        "compaction is reported before reclaim, as in Swift runBetaCycle"
    );
    assert_absent(&metrics, "neuronkit.dream.hnsw_compact_error");
    assert_absent(&metrics, "neuronkit.dream.hnsw_reclaim_error");
}

/// When BETA compaction and reclaim both return `false`, Swift reports
/// `hnsw_compact_error` and then `hnsw_reclaim_error`, each with tags `cycle` and
/// `error`. The ok variants are not emitted.
#[test]
fn beta_compact_and_reclaim_errors_emit_when_maintenance_returns_false() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    let mut hnsw = InMemoryHNSWGraphMaintenance::failing();
    let _ = daemon.run_beta_cycle_with_hnsw(T0, Some(&mut hnsw));
    let metrics = dream_metrics(&sink);
    drop(_guard);

    assert_error_metric(the_one(&metrics, "neuronkit.dream.hnsw_compact_error"), T0);
    assert_error_metric(the_one(&metrics, "neuronkit.dream.hnsw_reclaim_error"), T0);
    assert_absent(&metrics, "neuronkit.dream.hnsw_compact");
    assert_absent(&metrics, "neuronkit.dream.hnsw_reclaim");
    let order: Vec<&str> = names(&metrics)
        .into_iter()
        .filter(|n| *n == "neuronkit.dream.hnsw_compact_error" || *n == "neuronkit.dream.hnsw_reclaim_error")
        .collect();
    assert_eq!(
        order,
        vec!["neuronkit.dream.hnsw_compact_error", "neuronkit.dream.hnsw_reclaim_error"],
        "compaction error is reported before reclaim error"
    );
}

#[test]
fn alpha_vocab_anchor_throw_reports_auto_reindex_error_once() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe { error_on_vocab_anchor: true, ..Default::default() };
    daemon.check_corpus_growth(T0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);
    assert_error_metric(the_one(&metrics, "neuronkit.dream.auto_reindex_error"), T0);
    assert_absent(&metrics, "neuronkit.dream.auto_reindex_degraded");
    assert_eq!(daemon.daemon_state().last_reindex_vocab, -1);
}

#[test]
fn alpha_scoped_basis_throw_reports_scoped_basis_error_once() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));
    let mut daemon = low_threshold_daemon();
    let mut probe = InMemoryCorpusGrowthProbe { error_on_scoped_basis: true, ..Default::default() };
    daemon.check_corpus_growth(T0, &mut probe);
    let metrics = dream_metrics(&sink);
    drop(_guard);
    assert_error_metric(the_one(&metrics, "neuronkit.dream.scoped_basis_error"), T0);
    assert_absent(&metrics, "neuronkit.dream.scoped_basis_degraded");
}

