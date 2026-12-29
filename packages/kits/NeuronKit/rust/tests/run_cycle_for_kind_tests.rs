// codechi:test zit
//! Dispatch parity for `DreamingDaemon::run_cycle_for_kind`.
//!
//! Swift `DreamingDaemon.runCycleForKind(_:now:sessionID:)` routes a
//! `RemCycleKind` to the matching run-function:
//!   .alpha -> pump(now:sessionID:)
//!   .theta -> runThetaCycle(now:)
//!   .beta  -> runBetaCycle(now:)
//!   .omega -> runOmegaCycle(now:)
//! These vectors pin the Rust port to the same mapping. Each arm runs on a
//! fresh daemon with the same fixture as the direct method it should reach, and
//! the two results must match on report, daemon state, and sink output.
//!
//! The session id is consumed only by the ALPHA arm. THETA, BETA and OMEGA must
//! return the same result whatever id the caller passes.
//!
//! The dispatcher signature mirrors `pump`, with the kind placed first and
//! the caller's session id after `now`, matching Swift's explicit kind dispatch:
//!
//! ```text
//! pub fn run_cycle_for_kind<R, Q, S>(
//!     &mut self,
//!     kind: RemCycleKind,
//!     now_epoch_secs: f64,
//!     session_id: &str,
//!     reader: &R,
//!     reward_source: &Q,
//!     sink: &mut S,
//! ) -> Option<DreamingCycleReport>
//! ```
//!
//! where `R: DreamingSubstrateReader`, `Q: RewardSource`, `S: DreamingProposalSink`.
//! The Rust run-functions take fewer arguments (`run_beta_cycle` takes no reader
//! or sink), so the dispatcher passes only what each arm uses.

use neuron_kit::dreaming_cycle::{DreamingCycleReport, DreamingDaemonState, DreamingDiaryEntry};
use neuron_kit::rem_cycle_table::RemCycleKind;
use neuron_kit::{
    DreamingDaemon, DreamingPolicy, DreamingProposalSink, DreamingSubstrateReader,
    ProposeFrameOut, RecallTraceItem, RecallTraceRewardSource, TunnelLink,
};

/// Cycle timestamp used by every vector.
const T: f64 = 1_000_000.0;

/// Substrate with no traces, no drain windows, and no tunnels. The bracket
/// hooks fire inside `run_cycle`, which the ALPHA arm reaches through `pump`, so
/// an empty substrate is enough to observe the ALPHA path.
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

/// Substrate with a fixed trace list. THETA reads the traces, so this reader
/// gives THETA a real fixture to act on.
struct TraceReader {
    traces: Vec<RecallTraceItem>,
}

impl DreamingSubstrateReader for TraceReader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        self.traces.clone()
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
        Vec::new()
    }
    fn existing_tunnels(&self) -> Vec<TunnelLink> {
        Vec::new()
    }
}

/// Records every proposal, diary entry, and bracket hook, in call order. Bracket
/// entries are `(phase, session_id, now)` with phase `"start"` or `"end"`.
#[derive(Default)]
struct RecordingSink {
    proposals: Vec<ProposeFrameOut>,
    diaries: Vec<DreamingDiaryEntry>,
    brackets: Vec<(String, String, f64)>,
}

impl DreamingProposalSink for RecordingSink {
    fn propose(&mut self, frame: ProposeFrameOut) {
        self.proposals.push(frame);
    }
    fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry) {
        self.diaries.push(entry);
    }
    fn prune_recall_traces(&mut self, _cutoff_iso: &str) {}
    fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.brackets
            .push(("start".to_string(), session_id.to_string(), now_epoch_secs));
    }
    fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {
        self.brackets
            .push(("end".to_string(), session_id.to_string(), now_epoch_secs));
    }
}

/// Relaxed policy: the gate clears after one THETA bump, so THETA emits a
/// proposal on a two-drawer fixture. Matches the relaxed policy in
/// `dreaming_theta_tests.rs`.
fn relaxed_policy() -> DreamingPolicy {
    DreamingPolicy {
        min_success_rate: 0.1,
        min_confidence: 0.1,
        min_attempts: 1,
        tick_interval_ms: 30_000,
        event_observation_threshold: 3,
        ..DreamingPolicy::default()
    }
}

/// A used-or-unused recall trace for `target`.
fn trace(target: &str, used: bool) -> RecallTraceItem {
    RecallTraceItem {
        target: target.to_string(),
        used,
    }
}

/// Two used drawers, so THETA forms one pair and emits a proposal under the
/// relaxed policy.
fn two_used_traces() -> TraceReader {
    TraceReader {
        traces: vec![trace("x", true), trace("y", true)],
    }
}

/// Runs one arm on a fresh relaxed-policy daemon over the two-drawer fixture.
/// Returns the report, the daemon state after the call, and the sink contents.
fn run_arm(
    kind: RemCycleKind,
    session_id: &str,
) -> (
    Option<DreamingCycleReport>,
    DreamingDaemonState,
    RecordingSink,
) {
    let reader = two_used_traces();
    let mut sink = RecordingSink::default();
    let mut daemon = DreamingDaemon::new(relaxed_policy());
    let report = daemon.run_cycle_for_kind(
        kind,
        T,
        session_id,
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );
    (report, daemon.daemon_state(), sink)
}

/// Vector: the ALPHA arm returns what `pump` returns, with the same brackets,
/// the same daemon state, and the same proposals. Uses the timer path's first
/// fire, which always runs.
#[test]
fn alpha_arm_matches_direct_pump() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut direct_sink = RecordingSink::default();
    let mut arm_sink = RecordingSink::default();
    let mut direct = DreamingDaemon::new(DreamingPolicy::default());
    let mut arm = DreamingDaemon::new(DreamingPolicy::default());

    let direct_report = direct.pump(
        T,
        "timer-1",
        &reader,
        &RecallTraceRewardSource,
        &mut direct_sink,
    );
    let arm_report = arm.run_cycle_for_kind(
        RemCycleKind::Alpha,
        T,
        "timer-1",
        &reader,
        &RecallTraceRewardSource,
        &mut arm_sink,
    );

    assert!(
        direct_report.is_some(),
        "setup: the first timer fire through pump must return a report"
    );
    assert_eq!(arm_report, direct_report, "ALPHA must return exactly what pump returns");
    assert_eq!(
        arm_sink.brackets, direct_sink.brackets,
        "ALPHA must emit the same bracket sequence as pump"
    );
    assert_eq!(
        arm.daemon_state(),
        direct.daemon_state(),
        "ALPHA must leave the daemon in the state pump leaves it in"
    );
}

/// Vector: the caller's session id reaches both brackets through the ALPHA arm,
/// and the bracket timestamp is the `now` the caller passed.
#[test]
fn alpha_arm_passes_caller_session_id_to_both_brackets() {
    let _guard = crate::serial::shared();
    let reader = EmptyReader;
    let mut sink = RecordingSink::default();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());

    let report = daemon.run_cycle_for_kind(
        RemCycleKind::Alpha,
        T,
        "caller-alpha",
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );

    assert!(report.is_some(), "setup: first ALPHA fire must return a report");
    assert_eq!(
        sink.brackets,
        vec![
            ("start".to_string(), "caller-alpha".to_string(), T),
            ("end".to_string(), "caller-alpha".to_string(), T),
        ],
        "both ALPHA brackets must carry the caller's id at the caller's now"
    );
}

/// Vector: the THETA arm returns what `run_theta_cycle` returns, with the same
/// proposals, diary entries, and daemon state, on a fixture where THETA emits.
#[test]
fn theta_arm_matches_direct_run_theta_cycle() {
    let reader = two_used_traces();
    let mut direct_sink = RecordingSink::default();
    let mut arm_sink = RecordingSink::default();
    let mut direct = DreamingDaemon::new(relaxed_policy());
    let mut arm = DreamingDaemon::new(relaxed_policy());

    let direct_report = direct.run_theta_cycle(T, &reader, &mut direct_sink);
    let arm_report = arm.run_cycle_for_kind(
        RemCycleKind::Theta,
        T,
        "ignored-by-theta",
        &reader,
        &RecallTraceRewardSource,
        &mut arm_sink,
    );

    assert!(direct_report.is_some(), "setup: THETA must return a report on two used drawers");
    assert!(
        !direct_sink.proposals.is_empty(),
        "setup: THETA must emit at least one proposal under the relaxed policy"
    );
    assert_eq!(arm_report, direct_report, "THETA must return exactly what run_theta_cycle returns");
    assert_eq!(
        arm_sink.proposals, direct_sink.proposals,
        "THETA must emit the same proposals as run_theta_cycle"
    );
    assert_eq!(
        arm_sink.diaries.len(),
        direct_sink.diaries.len(),
        "THETA must write the same number of diary entries as run_theta_cycle"
    );
    assert_eq!(
        arm.daemon_state(),
        direct.daemon_state(),
        "THETA must leave the daemon in the state run_theta_cycle leaves it in"
    );
}

/// Vector: the BETA arm returns what `run_beta_cycle` returns and leaves the
/// daemon in the same state. On a fresh daemon the direct call advances the
/// last-run timestamp, so the arm must advance it too.
#[test]
fn beta_arm_matches_direct_run_beta_cycle() {
    let reader = EmptyReader;
    let fresh_state = DreamingDaemon::new(DreamingPolicy::default()).daemon_state();
    let mut direct = DreamingDaemon::new(DreamingPolicy::default());
    let mut arm = DreamingDaemon::new(DreamingPolicy::default());
    let mut sink = RecordingSink::default();

    let direct_report = direct.run_beta_cycle(T);
    let arm_report = arm.run_cycle_for_kind(
        RemCycleKind::Beta,
        T,
        "ignored-by-beta",
        &reader,
        &RecallTraceRewardSource,
        &mut sink,
    );

    assert_ne!(
        direct.daemon_state(),
        fresh_state,
        "setup: run_beta_cycle must advance the daemon state on a fresh daemon"
    );
    assert_eq!(arm_report, direct_report, "BETA must return exactly what run_beta_cycle returns");
    assert_eq!(
        arm.daemon_state(),
        direct.daemon_state(),
        "BETA must leave the daemon in the state run_beta_cycle leaves it in"
    );
}

/// Vector: the OMEGA arm returns what `run_omega_cycle` returns and leaves the
/// daemon in the same state. With no tunnels, the direct call returns None and
/// still advances the last-run timestamp, so the arm must match both.
#[test]
fn omega_arm_matches_direct_run_omega_cycle() {
    let reader = EmptyReader;
    let fresh_state = DreamingDaemon::new(DreamingPolicy::default()).daemon_state();
    let mut direct_sink = RecordingSink::default();
    let mut arm_sink = RecordingSink::default();
    let mut direct = DreamingDaemon::new(DreamingPolicy::default());
    let mut arm = DreamingDaemon::new(DreamingPolicy::default());

    let direct_report = direct.run_omega_cycle(T, &reader, &mut direct_sink);
    let arm_report = arm.run_cycle_for_kind(
        RemCycleKind::Omega,
        T,
        "ignored-by-omega",
        &reader,
        &RecallTraceRewardSource,
        &mut arm_sink,
    );

    assert_ne!(
        direct.daemon_state(),
        fresh_state,
        "setup: run_omega_cycle must advance the daemon state on a fresh daemon"
    );
    assert_eq!(arm_report, direct_report, "OMEGA must return exactly what run_omega_cycle returns");
    assert_eq!(
        arm_sink.proposals, direct_sink.proposals,
        "OMEGA must emit the same proposals as run_omega_cycle"
    );
    assert_eq!(
        arm.daemon_state(),
        direct.daemon_state(),
        "OMEGA must leave the daemon in the state run_omega_cycle leaves it in"
    );
}

/// Vector: THETA does not use the session id. Two different ids give the same
/// report, the same daemon state, and the same proposals.
#[test]
fn theta_arm_ignores_session_id() {
    let (report_a, state_a, sink_a) = run_arm(RemCycleKind::Theta, "session-one");
    let (report_b, state_b, sink_b) = run_arm(RemCycleKind::Theta, "session-two");

    assert!(report_a.is_some(), "setup: THETA must return a report on two used drawers");
    assert_eq!(report_a, report_b, "THETA's report must not depend on the session id");
    assert_eq!(state_a, state_b, "THETA's daemon state must not depend on the session id");
    assert_eq!(
        sink_a.proposals, sink_b.proposals,
        "THETA's proposals must not depend on the session id"
    );
}

/// Vector: BETA does not use the session id. Two different ids give the same
/// report and the same daemon state.
#[test]
fn beta_arm_ignores_session_id() {
    let (report_a, state_a, _sink_a) = run_arm(RemCycleKind::Beta, "session-one");
    let (report_b, state_b, _sink_b) = run_arm(RemCycleKind::Beta, "session-two");

    assert_eq!(report_a, report_b, "BETA's report must not depend on the session id");
    assert_eq!(state_a, state_b, "BETA's daemon state must not depend on the session id");
}

/// Vector: OMEGA does not use the session id. Two different ids give the same
/// report, the same daemon state, and the same proposals.
#[test]
fn omega_arm_ignores_session_id() {
    let (report_a, state_a, sink_a) = run_arm(RemCycleKind::Omega, "session-one");
    let (report_b, state_b, sink_b) = run_arm(RemCycleKind::Omega, "session-two");

    assert_eq!(report_a, report_b, "OMEGA's report must not depend on the session id");
    assert_eq!(state_a, state_b, "OMEGA's daemon state must not depend on the session id");
    assert_eq!(
        sink_a.proposals, sink_b.proposals,
        "OMEGA's proposals must not depend on the session id"
    );
}
