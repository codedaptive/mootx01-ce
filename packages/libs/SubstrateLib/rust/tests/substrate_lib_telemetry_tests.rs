// codechi:test rit
// substrate_lib_telemetry_tests.rs
//
// Integration tests for SubstrateLib self-report telemetry.
//
// ## Test isolation strategy
//
// All tests that touch the `Intellectus` singleton (enabled/disabled gate
// or any emit fn) acquire `crate::serial::global_lock()` before proceeding.
// This serialises ALL telemetry tests in this module, preventing race
// conditions on the singleton's global enabled state. The lock is shared
// through tests/serial because every module of tests/main.rs runs in one
// process; this module is the only one that takes it.
//
// Non-telemetry calls use `ts: 0.0`. Any ts-filtered sink installed in
// one test discards samples with ts != sentinel, so 0.0 emissions from
// parallel non-telemetry test code are silently dropped.
//
// Sentinel ts values, grouped by test section:
//   §1 disabled gate  : 100_001.0, 100_002.0
//   §2 enabled gate   : 200_001.0, 200_002.0
//   §3 conformance    : 300_001.0
//   §4 recall         : 400_001.0, 400_002.0
//   §5 mutating verbs : 500_001.0 – 500_003.0
//   emit helpers      : 700_001.0 – 700_007.0
//
// ## Determinism
//
// Timestamps are always caller-supplied. No clock is read inside
// SubstrateLib. Every test that needs telemetry passes a unique
// Double sentinel as `ts`.

use std::sync::{Arc, Mutex};

use intellectus_lib::{Intellectus, NoOpSink, StatSample, StatsSink};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use substrate_lib::verbs::{LatticeAnchor, MutationKind, NounType, Substrate};
use substrate_lib::metric;
use substrate_lib::substrate_lib_telemetry::*;


// ─────────────────────────────────────────────────────────────────
// Ts-filtered sink: records only samples whose ts == sentinel.
// This discards emissions from parallel non-telemetry verb calls
// (which use ts: 0.0).
// ─────────────────────────────────────────────────────────────────

struct TsFilteredSink {
    sentinel: f64,
    samples: Mutex<Vec<StatSample>>,
}

impl TsFilteredSink {
    fn new(sentinel: f64) -> Self {
        TsFilteredSink {
            sentinel,
            samples: Mutex::new(Vec::new()),
        }
    }

    fn drain(&self) -> Vec<StatSample> {
        let mut guard = self.samples.lock().unwrap();
        std::mem::take(&mut *guard)
    }
}

impl StatsSink for TsFilteredSink {
    fn receive(&self, sample: StatSample) {
        if sample.ts() == self.sentinel {
            self.samples.lock().unwrap().push(sample);
        }
    }
}

// ─────────────────────────────────────────────────────────────────
// Test helpers
// ─────────────────────────────────────────────────────────────────

fn fresh_substrate() -> Substrate {
    let estate = 0x1234_5678_9abc_def0_0000_0000_0000_0000u128;
    Substrate::new(estate, HLC::new(0, 0, 1))
}

fn anchor() -> LatticeAnchor {
    LatticeAnchor::new(0x0a0a_0000_0000_0000, 0x1234)
}

fn fp() -> Fingerprint256 {
    Fingerprint256 {
        block0: 0xcafe_babe,
        block1: 0xdead_beef,
        block2: 0,
        block3: 0,
    }
}

// ─────────────────────────────────────────────────────────────────
// § 7 — Metric name constants (no singleton touching)
// ─────────────────────────────────────────────────────────────────

#[test]
fn metric_names_are_correct() {
    assert_eq!(metric::AUDIT_GATE_ADMIT_COUNT, "substratelib.audit_gate.admit_count");
    assert_eq!(metric::AUDIT_GATE_REJECT_COUNT, "substratelib.audit_gate.reject_count");
    assert_eq!(metric::VERB_CAPTURE_COUNT, "substratelib.verb.capture_count");
    assert_eq!(metric::VERB_MUTATE_COUNT, "substratelib.verb.mutate_count");
    assert_eq!(metric::VERB_WITHDRAW_COUNT, "substratelib.verb.withdraw_count");
    assert_eq!(metric::VERB_EXPUNGE_COUNT, "substratelib.verb.expunge_count");
    assert_eq!(metric::VERB_RECALL_COUNT, "substratelib.verb.recall_count");
    assert_eq!(metric::VERB_REANCHOR_COUNT, "substratelib.verb.reanchor_count");
    assert_eq!(metric::WRITE_GATE_ADMITTED_COUNT, "substratelib.write_gate.admitted_count");
    assert_eq!(metric::WRITE_GATE_REJECTED_COUNT, "substratelib.write_gate.rejected_count");
}

// ─────────────────────────────────────────────────────────────────
// § 1 — Disabled gate: no samples emitted
// ─────────────────────────────────────────────────────────────────

#[test]
fn disabled_gate_no_capture_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 100_001.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(false);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "test", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert!(
        samples.is_empty(),
        "disabled gate should emit zero samples, got {}",
        samples.len()
    );
}

#[test]
fn disabled_gate_no_reanchor_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 100_002.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(false);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "test", 0.0).unwrap();
    s.reanchor(id, anchor(), "test", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert!(
        samples.is_empty(),
        "disabled gate should emit zero samples, got {}",
        samples.len()
    );
}

// ─────────────────────────────────────────────────────────────────
// § 2 — Enabled gate: samples emitted with correct content
// ─────────────────────────────────────────────────────────────────

#[test]
fn enabled_gate_capture_emits_one_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 200_001.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "test", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(samples.len(), 1, "expected 1 capture sample");
    match &samples[0] {
        StatSample::Metric { name, value, ts, .. } => {
            assert_eq!(name, metric::VERB_CAPTURE_COUNT);
            assert_eq!(*value, 1.0);
            assert_eq!(*ts, sentinel);
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

#[test]
fn enabled_gate_reanchor_emits_one_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 200_002.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "test", 0.0).unwrap();
    s.reanchor(id, anchor(), "test", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(samples.len(), 1, "expected 1 reanchor sample");
    match &samples[0] {
        StatSample::Metric { name, ts, .. } => {
            assert_eq!(name, metric::VERB_REANCHOR_COUNT);
            assert_eq!(*ts, sentinel);
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

// ─────────────────────────────────────────────────────────────────
// § 3 — Conformance: disabled→enabled→disabled produces 0→1→0 samples
// ─────────────────────────────────────────────────────────────────

#[test]
fn conformance_gate_three_phase() {
    let _guard = crate::serial::global_lock();
    let sentinel = 300_001.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));

    // Phase A: disabled — no sample
    Intellectus::set_enabled(false);
    Intellectus::install(sink.clone());
    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", sentinel).unwrap();
    let phase_a = sink.drain();

    // Phase B: enabled — one sample
    Intellectus::set_enabled(true);
    let mut s2 = fresh_substrate();
    s2.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "b", sentinel).unwrap();
    let phase_b = sink.drain();

    // Phase C: disabled again — no sample
    Intellectus::set_enabled(false);
    let mut s3 = fresh_substrate();
    s3.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "c", sentinel).unwrap();
    let phase_c = sink.drain();

    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert!(phase_a.is_empty(), "phase A (disabled) should emit 0 samples");
    assert_eq!(phase_b.len(), 1, "phase B (enabled) should emit 1 sample");
    assert!(phase_c.is_empty(), "phase C (disabled) should emit 0 samples");
}

// ─────────────────────────────────────────────────────────────────
// § 4 — Recall telemetry
// ─────────────────────────────────────────────────────────────────

#[test]
fn recall_emits_result_count_tag() {
    let _guard = crate::serial::global_lock();
    let sentinel = 400_001.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    let results = s.recall(|r| r.noun_type == NounType::Drawer, None, sentinel);

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(results.len(), 2);
    assert_eq!(samples.len(), 1, "expected 1 recall sample");
    match &samples[0] {
        StatSample::Metric { name, tags, ts, .. } => {
            assert_eq!(name, metric::VERB_RECALL_COUNT);
            assert_eq!(*ts, sentinel);
            assert_eq!(tags.get("result_count"), Some(&"2".to_string()));
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

#[test]
fn recall_disabled_no_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 400_002.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(false);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    let _ = s.recall(|r| r.noun_type == NounType::Drawer, None, sentinel);

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert!(samples.is_empty(), "disabled gate should emit 0 recall samples");
}

// ─────────────────────────────────────────────────────────────────
// § 5 — Mutating verb telemetry
// ─────────────────────────────────────────────────────────────────

#[test]
fn mutate_emits_mutation_kind_tag() {
    let _guard = crate::serial::global_lock();
    let sentinel = 500_001.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    // pending -> accepted requires trust canonical, derived or proposed (S-1)
    let adj_pending: i64 = 1 | (3 << 18); // state=pending, trust=canonical
    let id = s.capture(NounType::Proposal, adj_pending, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    let adj_accepted: i64 = 3 | (3 << 18); // state=accepted, trust=canonical
    s.mutate(id, MutationKind::Confirm, adj_accepted, None, None, "a", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(samples.len(), 1, "expected 1 mutate sample");
    match &samples[0] {
        StatSample::Metric { name, tags, ts, .. } => {
            assert_eq!(name, metric::VERB_MUTATE_COUNT);
            assert_eq!(*ts, sentinel);
            assert_eq!(tags.get("mutation_kind"), Some(&"confirm".to_string()));
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

#[test]
fn withdraw_emits_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 500_002.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    s.withdraw(id, "a", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(samples.len(), 1, "expected 1 withdraw sample");
    match &samples[0] {
        StatSample::Metric { name, ts, .. } => {
            assert_eq!(name, metric::VERB_WITHDRAW_COUNT);
            assert_eq!(*ts, sentinel);
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

#[test]
fn expunge_emits_sample() {
    let _guard = crate::serial::global_lock();
    let sentinel = 500_003.0_f64;
    let sink = std::sync::Arc::new(TsFilteredSink::new(sentinel));
    Intellectus::set_enabled(true);
    Intellectus::install(sink.clone());

    let mut s = fresh_substrate();
    let id = s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "a", 0.0).unwrap();
    s.expunge(id, "test-reason", "a", sentinel).unwrap();

    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(std::sync::Arc::new(NoOpSink));

    assert_eq!(samples.len(), 1, "expected 1 expunge sample");
    match &samples[0] {
        StatSample::Metric { name, ts, .. } => {
            assert_eq!(name, metric::VERB_EXPUNGE_COUNT);
            assert_eq!(*ts, sentinel);
        }
        other => panic!("expected Metric, got {:?}", other),
    }
}

#[test]
fn two_captures_produce_two_count_metrics() {
    let _guard = crate::serial::global_lock();
    let ts = 700_001.0;
    let sink = Arc::new(TsFilteredSink::new(ts));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let mut s = fresh_substrate();
    for _ in 0..2 {
        s.capture(NounType::Drawer, 0, 0, 0, anchor(), fp(), None, None, "test", ts).unwrap();
    }
    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    assert_eq!(samples.iter().filter(|sample| matches!(sample, StatSample::Metric { name, .. } if name == metric::VERB_CAPTURE_COUNT)).count(), 2);
}

#[test]
fn capture_result_is_identical_regardless_of_monitoring() {
    let _guard = crate::serial::global_lock();
    let ts = 700_002.0;
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    let mut off = fresh_substrate();
    let id_off = off.capture(NounType::Drawer, 0x12, 0x34, 0x56, anchor(), fp(), None, None, "test", 0.0).unwrap();
    let sink = Arc::new(TsFilteredSink::new(ts));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let mut on = fresh_substrate();
    let id_on = on.capture(NounType::Drawer, 0x12, 0x34, 0x56, anchor(), fp(), None, None, "test", ts).unwrap();
    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    assert_eq!(id_off, id_on);
    assert_eq!(off.audit_events.len(), 1);
    assert_eq!(on.audit_events.len(), 1);
    assert_eq!(off.audit_events[0].row_id, on.audit_events[0].row_id);
    assert_eq!(off.audit_events[0].event_id, on.audit_events[0].event_id);
    let a = &off.rows[&id_off];
    let b = &on.rows[&id_on];
    assert_eq!((a.adjective_bitmap, a.operational_bitmap, a.provenance_bitmap), (b.adjective_bitmap, b.operational_bitmap, b.provenance_bitmap));
    assert_eq!(a.noun_type, b.noun_type);
    assert_eq!(a.state, b.state);
    assert!(!samples.is_empty());
}

#[test]
fn emit_helpers_are_no_ops_when_disabled() {
    let _guard = crate::serial::global_lock();
    let ts = 700_003.0;
    let sink = Arc::new(TsFilteredSink::new(ts));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);
    emit_audit_gate_admit("1", ts);
    emit_audit_gate_reject("test", ts);
    emit_write_gate_admitted("capture", ts);
    emit_write_gate_rejected("capture", "test", ts);
    emit_verb_capture_count("1", ts);
    emit_verb_mutate_count("confirm", ts);
    emit_verb_withdraw_count(ts);
    emit_verb_expunge_count(ts);
    emit_verb_recall_count(0, ts);
    emit_verb_reanchor_count(ts);
    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    assert!(samples.is_empty());
}

fn capture_metric(ts: f64, emit: impl FnOnce(f64)) -> Vec<StatSample> {
    let sink = Arc::new(TsFilteredSink::new(ts));
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    emit(ts);
    let samples = sink.drain();
    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
    samples
}

#[test]
fn emit_audit_gate_admit_emits_when_enabled() {
    let _guard = crate::serial::global_lock();
    let samples = capture_metric(700_004.0, |ts| emit_audit_gate_admit("1", ts));
    assert_eq!(samples.len(), 1);
    match &samples[0] {
        StatSample::Metric { name, value, tags, ts } => {
            assert_eq!(name, metric::AUDIT_GATE_ADMIT_COUNT);
            assert_eq!(*value, 1.0);
            assert_eq!(tags.get("noun_type").map(String::as_str), Some("1"));
            assert_eq!(*ts, 700_004.0);
        }
        other => panic!("expected Metric, got {other:?}"),
    }
}

#[test]
fn emit_audit_gate_reject_emits_when_enabled() {
    let _guard = crate::serial::global_lock();
    let samples = capture_metric(700_005.0, |ts| emit_audit_gate_reject("undeclaredField", ts));
    assert_eq!(samples.len(), 1);
    match &samples[0] {
        StatSample::Metric { name, tags, .. } => {
            assert_eq!(name, metric::AUDIT_GATE_REJECT_COUNT);
            assert_eq!(tags.get("violation").map(String::as_str), Some("undeclaredField"));
        }
        other => panic!("expected Metric, got {other:?}"),
    }
}

#[test]
fn emit_write_gate_admitted_emits_when_enabled() {
    let _guard = crate::serial::global_lock();
    let samples = capture_metric(700_006.0, |ts| emit_write_gate_admitted("capture", ts));
    assert_eq!(samples.len(), 1);
    match &samples[0] {
        StatSample::Metric { name, tags, .. } => {
            assert_eq!(name, metric::WRITE_GATE_ADMITTED_COUNT);
            assert_eq!(tags.get("verb").map(String::as_str), Some("capture"));
        }
        other => panic!("expected Metric, got {other:?}"),
    }
}

#[test]
fn emit_write_gate_rejected_emits_when_enabled() {
    let _guard = crate::serial::global_lock();
    let samples = capture_metric(700_007.0, |ts| emit_write_gate_rejected("mutate", "illegalValue", ts));
    assert_eq!(samples.len(), 1);
    match &samples[0] {
        StatSample::Metric { name, tags, .. } => {
            assert_eq!(name, metric::WRITE_GATE_REJECTED_COUNT);
            assert_eq!(tags.get("verb").map(String::as_str), Some("mutate"));
            assert_eq!(tags.get("reason").map(String::as_str), Some("illegalValue"));
        }
        other => panic!("expected Metric, got {other:?}"),
    }
}
