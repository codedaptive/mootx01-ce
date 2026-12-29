// codechi:test zit
//! Caller-owned dream-cycle session id (contract §A, vectors V1–V5).
//!
//! The dreaming cycle no longer mints its own bracket identity. Every entry
//! point takes `session_id: &str` and the cycle hands that exact string to
//! `DreamingProposalSink::dream_cycle_will_start` and `dream_cycle_did_end`.
//! These tests pin that the id arrives verbatim on both brackets, through
//! each public entry point, and that two cycles carry the two ids given.
//!
//! The recording sink here mirrors the in-file `BracketRecordingSink` in
//! `src/dreaming_cycle.rs`, reproduced because integration tests cannot reach
//! `#[cfg(test)]` items.

use neuron_kit::dreaming_cycle::{
    DreamingDiaryEntry, InMemoryCorpusGrowthProbe,
};
use neuron_kit::{
    DreamingDaemon, DreamingPolicy, DreamingProposalSink, DreamingSubstrateReader,
    DreamingTriggerMode, ProposeFrameOut, RecallTraceItem, RecallTraceRewardSource, TunnelLink,
};

/// Cycle timestamp used by every vector that does not name its own.
const T: f64 = 1_000_000.0;

/// A reader with no traces, no drain windows, and no tunnels. The bracket
/// markers fire unconditionally at the top and bottom of a cycle, so an
/// empty substrate is enough to observe them.
struct EmptyReader;

impl DreamingSubstrateReader for EmptyReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        Vec::new()
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        Vec::new()
    }
    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        Vec::new()
    }
}

/// Records the `(phase, session_id, now)` triple of each bracket hook.
/// Phase is `"start"` for `dream_cycle_will_start` and `"end"` for
/// `dream_cycle_did_end`, so one vector holds the whole bracket sequence in
/// call order.
#[derive(Default)]
struct BracketSink {
    events: Vec<(String, String, f64)>,
}

impl DreamingProposalSink for BracketSink {
    fn propose(&mut self, _frame: ProposeFrameOut) {}
    fn record_cycle_diary(&mut self, _entry: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _cutoff_iso: &str) {}
    fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.events
            .push(("start".to_string(), session_id.to_string(), now_epoch_secs));
    }
    fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.events
            .push(("end".to_string(), session_id.to_string(), now_epoch_secs));
    }
}

/// Build one expected bracket entry for an assertion.
fn bracket(phase: &str, session_id: &str, now: f64) -> (String, String, f64) {
    (phase.to_string(), session_id.to_string(), now)
}

// ── V1: run_cycle carries the caller's id on both brackets ────────────────────

/// V1: `run_cycle` with id `"cycle-a"` at T emits exactly one start and one
/// end, both carrying `"cycle-a"` and both carrying T.
#[test]
fn v1_run_cycle_brackets_carry_caller_session_id() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let _ = daemon.run_cycle(T, "cycle-a", &reader, &RecallTraceRewardSource, &mut sink);

    assert_eq!(
        sink.events,
        vec![bracket("start", "cycle-a", T), bracket("end", "cycle-a", T)],
        "both brackets must carry the caller-supplied id verbatim",
    );
}

// ── V2: consecutive cycles use the ids they are given, in order ───────────────

/// V2: two cycles with ids `"cycle-a"` then `"cycle-b"` produce four markers
/// in call order, each pair carrying its own cycle's id. This replaces the
/// old `dream_cycle_brackets_distinct_sessions` contract, which asserted the
/// daemon minted distinct ids. Now the caller owns identity, so the cycle
/// must use the id it is given and nothing else.
#[test]
fn v2_consecutive_cycles_carry_their_own_caller_ids_in_order() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let t2 = T + 60.0;
    let _ = daemon.run_cycle(T, "cycle-a", &reader, &RecallTraceRewardSource, &mut sink);
    let _ = daemon.run_cycle(t2, "cycle-b", &reader, &RecallTraceRewardSource, &mut sink);

    assert_eq!(
        sink.events,
        vec![
            bracket("start", "cycle-a", T),
            bracket("end", "cycle-a", T),
            bracket("start", "cycle-b", t2),
            bracket("end", "cycle-b", t2),
        ],
        "each cycle's brackets must carry the id that cycle was given, in call order",
    );
}

// ── V3: pump's first timer fire carries the caller's id ───────────────────────

/// V3: `pump(T, "timer-1")` on a fresh timer-mode daemon fires (first timer
/// call always fires), and both brackets carry `"timer-1"`.
#[test]
fn v3_pump_first_timer_fire_carries_caller_session_id() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let report = daemon.pump(T, "timer-1", &reader, &RecallTraceRewardSource, &mut sink);

    assert!(report.is_some(), "first timer call must fire");
    assert_eq!(
        sink.events,
        vec![bracket("start", "timer-1", T), bracket("end", "timer-1", T)],
        "the timer path must pass its caller-supplied id to both brackets",
    );
}

// ── V4: pump_on_event carries the caller's id in event and hybrid modes ───────

/// V4 (event mode): `pump_on_event(threshold, T, "event-1")` in `.event` mode
/// with an observation count at the threshold fires, and both brackets carry
/// `"event-1"`.
#[test]
fn v4_pump_on_event_event_mode_carries_caller_session_id() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let policy = DreamingPolicy::default();
    let threshold = policy.event_observation_threshold;
    let mut daemon = DreamingDaemon::with_trigger_mode(policy, DreamingTriggerMode::Event);

    let report = daemon.pump_on_event(
        threshold,
        T,
        "event-1",
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );

    assert!(report.is_some(), "an observation count at the threshold must fire in event mode");
    assert_eq!(
        sink.events,
        vec![bracket("start", "event-1", T), bracket("end", "event-1", T)],
        "the event path must pass its caller-supplied id to both brackets",
    );
}

/// V4 (hybrid mode): the same `pump_on_event` contract holds in `.hybrid`,
/// where the event path is active alongside the timer path.
#[test]
fn v4_pump_on_event_hybrid_mode_carries_caller_session_id() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let policy = DreamingPolicy::default();
    let threshold = policy.event_observation_threshold;
    let mut daemon = DreamingDaemon::with_trigger_mode(policy, DreamingTriggerMode::Hybrid);

    let report = daemon.pump_on_event(
        threshold,
        T,
        "event-1",
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );

    assert!(report.is_some(), "an observation count at the threshold must fire in hybrid mode");
    assert_eq!(
        sink.events,
        vec![bracket("start", "event-1", T), bracket("end", "event-1", T)],
        "the hybrid event path must pass its caller-supplied id to both brackets",
    );
}

// ── V5: run_cycle_with_probe carries the caller's id ──────────────────────────

/// V5: `run_cycle_with_probe(T, "probe-1", ..., None)` carries `"probe-1"` on
/// both brackets. The probe is absent, so this exercises the bracket path
/// alone with no auto-reindex side effects. The turbofish names the probe
/// type because `None` alone does not let the compiler infer `P`.
#[test]
fn v5_run_cycle_with_probe_none_carries_caller_session_id() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = BracketSink::default();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let _ = daemon.run_cycle_with_probe::<_, _, _, InMemoryCorpusGrowthProbe>(
        T,
        "probe-1",
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
        None,
    );

    assert_eq!(
        sink.events,
        vec![bracket("start", "probe-1", T), bracket("end", "probe-1", T)],
        "run_cycle_with_probe must pass its caller-supplied id to both brackets",
    );
}
