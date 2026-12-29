//! The dreaming daemon's per-cycle ORCHESTRATION (steps 1-7; NEURONKIT_SPEC
//! § 12) over seam traits. Where `dreaming_decision` owns the
//! DECISIONS, this module owns the SEQUENCE that wraps them: reduce reward
//! per target (step 1), gather candidates + existing tunnels (steps 2, 5),
//! delegate to `dreaming_decision::decide` (steps 3-6), send REM-ALPHA's
//! cleared pairs to the dream sink or emit a THETA proposal per cleared
//! candidate, carry `consolidated` / `proposed_keys` across cycles, and write
//! exactly one diary entry (step 7).
//!
//! ── Why seam traits, not a live estate binding ───────────────────────
//! The READ seam (recall traces, co-recall counts, dreamed tunnels, tunnel rows) is backable by
//! the `Estate` today. The WRITE seam's `propose` and `write_dreamed_tunnels`
//! go through `EstateDreamingSink` (the production adapter). The adapter routes all writes
//! through the GLK `EstateCoordinator` verb surface (B-1-compliant). The
//! orchestration is pure: it talks to the `DreamingSubstrateReader` /
//! `DreamingProposalSink` / `RewardSource` traits and is gated with
//! deterministic fakes.
//!
//! Determinism: no clock, no RNG. The daemon carries `cycle_count` and the
//! caller supplies any time-derived inputs through the seam.
//
// Over 150 lines only because the inline test module stays in the root so test IDs hold (S-540); the code above the tests is 99 lines.

mod recall_trace_item;
mod tunnel_link;
mod dreaming_tunnel_item;
mod propose_frame_out;
mod dream_tunnel_pair;
mod dreaming_diary_entry;
mod dreaming_cycle_report;
mod reward_source_kind;
mod dreaming_policy;
mod default_for_dreaming_policy;
mod dreaming_policy_store;
mod dreaming_daemon_state;
mod in_memory_dreaming_policy_store;
mod in_memory_dreaming_policy_store_impl;
mod dreaming_policy_store_for_in_memory_dreaming_policy_store;
mod dreaming_substrate_reader;
mod reward_source;
mod recall_trace_reward_source;
mod reward_source_for_recall_trace_reward_source;
mod explicit_diary_reward_source;
mod explicit_diary_reward_source_impl;
mod reward_source_for_explicit_diary_reward_source;
mod dreaming_proposal_sink;
mod recall_trace_retention_days;
mod dreaming_daemon_impl;
mod alpha_suppressed_keys;
mod theta_suppressed_keys;
mod tunnel_key;
mod corpus_growth_probe;
mod dreaming_error;
mod display_for_dreaming_error;
mod error_for_dreaming_error;
mod dreaming_policy_load_error;
mod display_for_dreaming_policy_load_error;
mod error_for_dreaming_policy_load_error;
mod in_memory_corpus_growth_probe;
mod in_memory_corpus_growth_probe_impl;
mod corpus_growth_probe_for_in_memory_corpus_growth_probe;
mod auto_reindex_vocab_growth_fraction;
mod auto_reindex_vocab_growth_floor;
mod theta_basis_retrain_hook;
mod in_memory_theta_basis_retrain_hook;
mod in_memory_theta_basis_retrain_hook_impl;
mod theta_basis_retrain_hook_for_in_memory_theta_basis_retrain_hook;
mod dreaming_daemon;
mod beta_prune_window;
mod pair_last_seen;
mod settle_proposed_keys;
mod rem_alpha_reward_window_since;
mod rem_alpha_reward_window_since_ms;
mod rem_alpha_reward_window_since_epoch_ms;

pub use recall_trace_item::RecallTraceItem;
pub use tunnel_link::TunnelLink;
pub use dreaming_tunnel_item::DreamingTunnelItem;
pub use propose_frame_out::ProposeFrameOut;
pub use dream_tunnel_pair::DreamTunnelPair;
pub use dreaming_diary_entry::DreamingDiaryEntry;
pub use dreaming_cycle_report::DreamingCycleReport;
pub use reward_source_kind::RewardSourceKind;
pub use dreaming_policy::DreamingPolicy;
pub use dreaming_policy_store::DreamingPolicyStore;
pub use dreaming_daemon_state::DreamingDaemonState;
pub use in_memory_dreaming_policy_store::InMemoryDreamingPolicyStore;
pub use dreaming_substrate_reader::DreamingSubstrateReader;
pub use reward_source::RewardSource;
pub use recall_trace_reward_source::RecallTraceRewardSource;
pub use explicit_diary_reward_source::ExplicitDiaryRewardSource;
pub use dreaming_proposal_sink::DreamingProposalSink;
pub use recall_trace_retention_days::RECALL_TRACE_RETENTION_DAYS;
pub use tunnel_key::tunnel_key;
pub use corpus_growth_probe::CorpusGrowthProbe;
pub use dreaming_error::DreamingError;
pub use dreaming_policy_load_error::DreamingPolicyLoadError;
pub use in_memory_corpus_growth_probe::InMemoryCorpusGrowthProbe;
pub use auto_reindex_vocab_growth_fraction::AUTO_REINDEX_VOCAB_GROWTH_FRACTION;
pub use auto_reindex_vocab_growth_floor::AUTO_REINDEX_VOCAB_GROWTH_FLOOR;
pub use theta_basis_retrain_hook::ThetaBasisRetrainHook;
pub use in_memory_theta_basis_retrain_hook::InMemoryThetaBasisRetrainHook;
pub use dreaming_daemon::DreamingDaemon;
pub use beta_prune_window::DEFAULT_BETA_PRUNE_WINDOW_SECS;
pub use rem_alpha_reward_window_since::rem_alpha_reward_window_since;
pub use rem_alpha_reward_window_since_ms::rem_alpha_reward_window_since_ms;
pub use rem_alpha_reward_window_since_epoch_ms::rem_alpha_reward_window_since_epoch_ms;

#[cfg(test)]
use crate::dreaming_decision::candidate_key;
#[cfg(test)]
use crate::solver_bandit::DreamingTriggerMode;

#[cfg(test)]
mod tests {
    use super::*;

    /// Drain-once FakeReader with interior-mutable window queue.
    /// The `DreamingSubstrateReader` trait takes `&self`, but drain is
    /// stateful (pop-once). We use `RefCell` for interior mutability — safe
    /// in single-threaded test contexts.
    struct FakeReaderMut {
        traces: Vec<RecallTraceItem>,
        window_batches: std::cell::RefCell<std::collections::VecDeque<Vec<Vec<String>>>>,
        // Backs `existing_tunnels()`. ALPHA and THETA suppress the pairs in
        // `dreamed_active_tunnels` and the declared rows of
        // `existing_tunnel_rows` (empty here); seed `dreamed_tunnels` to test dedup.
        tunnels: Vec<TunnelLink>,
        /// Active dreamed tunnels returned by dreamed_active_tunnels().
        /// Seed these to verify ALPHA duplicate suppression excludes retired tunnels.
        dreamed_tunnels: Vec<DreamingTunnelItem>,
    }
    impl FakeReaderMut {
        /// Seed with explicit batches (one per drain call) and tunnel links.
        fn new(
            traces: Vec<RecallTraceItem>,
            batches: Vec<Vec<Vec<String>>>,
            tunnels: Vec<TunnelLink>,
        ) -> Self {
            Self {
                traces,
                window_batches: std::cell::RefCell::new(batches.into()),
                tunnels,
                dreamed_tunnels: vec![],
            }
        }
        /// Seed with explicit batches and active dreamed tunnels (for ALPHA dedup tests).
        fn new_with_dreamed(
            traces: Vec<RecallTraceItem>,
            batches: Vec<Vec<Vec<String>>>,
            dreamed_tunnels: Vec<DreamingTunnelItem>,
        ) -> Self {
            Self {
                traces,
                window_batches: std::cell::RefCell::new(batches.into()),
                tunnels: vec![],
                dreamed_tunnels,
            }
        }
        /// No drain windows, no tunnels.
        fn empty() -> Self {
            Self::new(vec![], vec![], vec![])
        }
        /// Seed traces only.
        fn with_traces(traces: Vec<RecallTraceItem>) -> Self {
            Self::new(traces, vec![], vec![])
        }
    }
    impl DreamingSubstrateReader for FakeReaderMut {
        fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
            self.traces.clone()
        }
        fn drain_dreaming_window(&self) -> Vec<Vec<String>> {
            let mut q = self.window_batches.borrow_mut();
            q.pop_front().unwrap_or_default()
        }
        fn existing_tunnels(&self) -> Vec<TunnelLink> {
            self.tunnels.clone()
        }
        fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> {
            self.dreamed_tunnels.clone()
        }
    }

    /// Records what the cycle wrote.
    #[derive(Default)]
    struct RecordingSink {
        proposals: Vec<ProposeFrameOut>,
        diaries: Vec<DreamingDiaryEntry>,
        prune_cutoffs: Vec<String>,
        dream_calls: Vec<(Vec<DreamTunnelPair>, String, f64)>,
    }
    impl DreamingProposalSink for RecordingSink {
        fn write_dreamed_tunnels(&mut self, pairs: &[DreamTunnelPair], changed_by: &str, now_epoch_secs: f64) {
            self.dream_calls.push((pairs.to_vec(), changed_by.to_string(), now_epoch_secs));
        }
        fn propose(&mut self, frame: ProposeFrameOut) {
            self.proposals.push(frame);
        }
        fn record_cycle_diary(&mut self, entry: DreamingDiaryEntry) {
            self.diaries.push(entry);
        }
        fn prune_recall_traces(&mut self, cutoff_iso: &str) {
            self.prune_cutoffs.push(cutoff_iso.to_string());
        }
    }

    /// Records lifecycle hook calls.
    #[derive(Default)]
    struct BracketRecordingSink {
        events: Vec<(String, String, f64)>,
    }
    impl DreamingProposalSink for BracketRecordingSink {
        fn propose(&mut self, _frame: ProposeFrameOut) {}
        fn record_cycle_diary(&mut self, _entry: DreamingDiaryEntry) {}
        fn prune_recall_traces(&mut self, _cutoff_iso: &str) {}
        fn dream_cycle_will_start(&mut self, session_id: &str, now_epoch_secs: f64) {
            self.events.push(("start".to_string(), session_id.to_string(), now_epoch_secs));
        }
        fn dream_cycle_did_end(&mut self, session_id: &str, now_epoch_secs: f64) {
            self.events.push(("end".to_string(), session_id.to_string(), now_epoch_secs));
        }
    }

    /// One cycle emits exactly one start/end pair sharing a session id,
    /// both hooks receiving the cycle's deterministic `now`.
    #[test]
    fn dream_cycle_brackets_share_session() {
        let reader = FakeReaderMut::new(vec![], vec![], vec![]);
        let mut sink = BracketRecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let _ = d.run_cycle(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);

        assert_eq!(sink.events.len(), 2, "exactly one start and one end per cycle");
        assert_eq!(sink.events[0].0, "start");
        assert_eq!(sink.events[1].0, "end");
        assert_eq!(sink.events[0].1, sink.events[1].1, "both ends carry the same session id");
        assert!(!sink.events[0].1.is_empty());
        assert!(sink.events.iter().all(|e| e.2 == 1_000_000.0));
    }

    /// Each cycle preserves the session id supplied by its caller.
    #[test]
    fn dream_cycle_brackets_use_caller_sessions() {
        let reader = FakeReaderMut::new(vec![], vec![], vec![]);
        let mut sink = BracketRecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let _ = d.run_cycle(1_000_000.0, "cycle-a", &reader, &RecallTraceRewardSource, &mut sink);
        let _ = d.run_cycle(1_000_060.0, "cycle-b", &reader, &RecallTraceRewardSource, &mut sink);

        assert_eq!(sink.events, vec![
            ("start".to_string(), "cycle-a".to_string(), 1_000_000.0),
            ("end".to_string(), "cycle-a".to_string(), 1_000_000.0),
            ("start".to_string(), "cycle-b".to_string(), 1_000_060.0),
            ("end".to_string(), "cycle-b".to_string(), 1_000_060.0),
        ]);
    }

    fn trace(target: &str, used: bool) -> RecallTraceItem {
        RecallTraceItem {
            target: target.to_string(),
            used,
        }
    }
    /// Build one window (one co-recall event) containing the given drawer IDs.
    fn window(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }
    /// Build a DreamingTunnelItem (active dreamed tunnel) for ALPHA dedup tests.
    /// The id is synthetic — ALPHA only uses source/target for the candidate key.
    fn dreamed_link(a: &str, b: &str) -> DreamingTunnelItem {
        DreamingTunnelItem {
            id: format!("{a}-{b}-dream"),
            source_drawer_id: a.to_string(),
            target_drawer_id: b.to_string(),
        }
    }

    fn passing_reader() -> FakeReaderMut {
        FakeReaderMut::new(
            vec![trace("a", true), trace("b", true)],
            vec![vec![window(&["b", "a"]); 9]],
            vec![],
        )
    }

    fn ab_pair() -> DreamTunnelPair {
        DreamTunnelPair { source_drawer_id: "a".into(), target_drawer_id: "b".into() }
    }

    #[test]
    fn alpha_passing_candidate_reaches_dream_sink_not_propose() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut sink = RecordingSink::default();
        let report = daemon.run_cycle(1_000_000.5, "cycle", &passing_reader(), &RecallTraceRewardSource, &mut sink);
        assert_eq!(sink.dream_calls, vec![(vec![ab_pair()], "dreaming-daemon".into(), 1_000_000.5)]);
        assert!(sink.proposals.is_empty());
        assert!(report.proposals_emitted.is_empty());
        assert_eq!(report.dreamed_tunnel_pairs, vec![ab_pair()]);
        assert!(sink.diaries[0].entry.contains("proposed 0"));
        assert!(daemon.daemon_state().proposed_keys.is_empty());
    }

    #[test]
    fn alpha_retired_dreamed_pair_reaches_sink_again() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut sink = RecordingSink::default();
        daemon.run_cycle(1_000_000.0, "first", &passing_reader(), &RecallTraceRewardSource, &mut sink);
        daemon.run_cycle(1_030_000.0, "second", &passing_reader(), &RecallTraceRewardSource, &mut sink);
        assert_eq!(sink.dream_calls, vec![
            (vec![ab_pair()], "dreaming-daemon".into(), 1_000_000.0),
            (vec![ab_pair()], "dreaming-daemon".into(), 1_030_000.0),
        ]);
        assert!(sink.proposals.is_empty());
    }

    #[test]
    fn alpha_ignores_proposal_history_for_dreamed_pairs() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut state = daemon.daemon_state();
        state.proposed_keys = vec!["a|b".into()];
        daemon.restore_state(state);
        let mut sink = RecordingSink::default();
        let report = daemon.run_cycle(1_000_000.0, "cycle", &passing_reader(), &RecallTraceRewardSource, &mut sink);
        assert_eq!(sink.dream_calls, vec![(vec![ab_pair()], "dreaming-daemon".into(), 1_000_000.0)]);
        assert_eq!(report.dreamed_tunnel_pairs, vec![ab_pair()]);
        assert!(sink.proposals.is_empty());
    }

    #[test]
    fn theta_candidates_still_propose() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy { min_attempts: 1, ..DreamingPolicy::default() });
        let mut sink = RecordingSink::default();
        let report = daemon.run_theta_cycle(1_000_000.0, &passing_reader(), &mut sink).unwrap();
        assert_eq!(sink.proposals.len(), 1);
        assert_eq!(sink.proposals[0].target, "a");
        assert_eq!(sink.proposals[0].kind, "miningPattern");
        assert!(sink.dream_calls.is_empty());
        assert!(report.dreamed_tunnel_pairs.is_empty());
        assert_eq!(report.proposals_emitted.len(), 1);
    }

    // DC-1: a strong, novel candidate is sent as a pair; report + reward map and
    // the single diary entry are assembled.
    // Reward targets are drawer IDs (a, b); 9 drain windows build
    // coRecallCount(a,b)=9 so the minAttempts gate clears easily.
    #[test]
    fn dc1_strong_candidate_proposes_and_reports() {
        // 9 co-recall events for (a, b); traces a+b used → high reward, high confidence.
        let reader = FakeReaderMut::new(
            vec![trace("a", true), trace("b", true)],
            vec![vec![
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
            ]],
            vec![],
        );
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        // Injected now — deterministic test timestamp (epoch-seconds f64).
        let report = d.run_cycle(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);

        assert_eq!(report.candidates_considered, 1);
        assert!(report.proposals_emitted.is_empty());
        assert_eq!(report.dreamed_tunnel_pairs, vec![ab_pair()]);
        // Reward targets are drawer IDs (a, b), same as the window endpoints.
        assert_eq!(report.reward_by_target["a"], 1.0);
        assert_eq!(report.reward_by_target["b"], 1.0);
        let key = candidate_key("a", "b");
        assert!(report.candidate_scores[&key] >= 0.7);
        assert!(sink.proposals.is_empty());
        assert_eq!(sink.diaries.len(), 1, "exactly one diary entry per cycle");
        assert_eq!(sink.diaries[0].wing, "wing_dreaming-daemon");
        assert_eq!(sink.diaries[0].agent_name, "dreaming-daemon");
        assert_eq!(
            sink.diaries[0].entry,
            "dreaming cycle 1: considered 1, proposed 0, suppressed 0, below-threshold 0"
        );
    }

    // DC-PRUNE: the cycle prunes recall traces once, with a 30-day cutoff
    // derived from the injected `now`. Runs after the reward sweep.
    #[test]
    fn dc_prune_recall_traces_fires_once_with_thirty_day_cutoff() {
        let reader = FakeReaderMut::with_traces(vec![trace("r1", true)]);
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let now_secs = 1_700_000_000.5_f64;
        let _ = d.run_cycle(now_secs, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);

        assert_eq!(sink.prune_cutoffs.len(), 1, "prune must fire exactly once per cycle");
        assert_eq!(sink.prune_cutoffs[0], "2023-10-15T22:13:20.500Z");
    }

    // DC-2: a candidate duplicating an existing drawer-to-drawer tunnel is
    // suppressed, not proposed. 9 windows → coRecallCount(a,b)=9; traces a+b
    // used → high confidence; but the pair duplicates an existing tunnel → suppressed.
    #[test]
    fn dc2_existing_tunnel_suppresses() {
        // ALPHA suppresses the pairs of dreamed_active_tunnels() and of the
        // declared rows in existing_tunnel_rows() (not existing_tunnels()).
        // Seed an active dreamed tunnel for (a,b) so the pair is suppressed.
        // This verifies that a LIVE dreamed tunnel blocks re-proposal; a
        // retired dreamed tunnel leaves the suppression set.
        let reader = FakeReaderMut::new_with_dreamed(
            vec![trace("a", true), trace("b", true)],
            vec![vec![
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
            ]],
            vec![dreamed_link("a", "b")],
        );
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let report = d.run_cycle(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(report.dreamed_tunnel_pairs.is_empty());
        assert!(sink.dream_calls.is_empty());
        assert!(report.suppressed_duplicates >= 1);
    }

    // DC-3: EWC++ across two cycles. Cycle 1: 9 windows for (a,b); traces a+b
    // used → consolidates high score, sends the pair. Cycle 2: 9 more windows for same
    // pair; traces a+b unused → fresh score collapses; EWC++ retains consolidated
    // score ≥ 0.7; an active dreamed tunnel suppresses the pair.
    #[test]
    fn dc3_ewc_preserves_and_b4_suppresses_across_cycles() {
        let key = candidate_key("a", "b");
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let mut sink = RecordingSink::default();

        // Cycle 1: used traces → high confidence.
        let r1 = FakeReaderMut::new(
            vec![trace("a", true), trace("b", true)],
            vec![vec![
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
            ]],
            vec![],
        );
        let first = d.run_cycle(1_000_000.0, "test-cycle", &r1, &RecallTraceRewardSource, &mut sink);
        assert_eq!(first.dreamed_tunnel_pairs, vec![ab_pair()]);
        assert!(first.candidate_scores[&key] >= 0.7);

        // Cycle 2: same pair, traces now unused → fresh score collapses.
        // EWC++ retention: max(~0.05, 0.88 × 0.9) = 0.792 ≥ 0.7. ✓
        let r2 = FakeReaderMut::new_with_dreamed(
            vec![trace("a", false), trace("b", false)],
            vec![vec![
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
                window(&["a", "b"]), window(&["a", "b"]), window(&["a", "b"]),
            ]],
            vec![dreamed_link("a", "b")],
        );
        let second = d.run_cycle(1_030_000.0, "test-cycle", &r2, &RecallTraceRewardSource, &mut sink);
        assert_eq!(
            second.dreamed_tunnel_pairs.len(),
            0,
            "the active dreamed tunnel suppresses the pair"
        );
        assert_eq!(second.suppressed_duplicates, 1);
        assert!(
            second.candidate_scores[&key] >= 0.7,
            "EWC++ preserved the prior association, got {}",
            second.candidate_scores[&key]
        );
        // Two cycles => two diary entries; the second counts cycle 2.
        assert_eq!(sink.diaries.len(), 2);
        assert!(sink.diaries[1].entry.starts_with("dreaming cycle 2:"));
    }

    // PS-1: InMemoryDreamingPolicyStore starts empty; save then load returns
    // the saved policy (in-memory round-trip).
    #[test]
    fn ps1_in_memory_store_empty_then_round_trip() {
        let mut store = InMemoryDreamingPolicyStore::new(None);
        // Empty store try-loads Ok(None).
        assert_eq!(store.try_load_policy(), Ok(None), "empty store try-loads Ok(None)");
        // Save a non-default policy; load returns it.
        let custom = DreamingPolicy {
            min_success_rate: 0.8,
            min_confidence: 0.9,
            min_attempts: 5,
            tick_interval_ms: 60_000,
            event_observation_threshold: 1,
            ..DreamingPolicy::default()
        };
        store.save_policy(custom);
        assert_eq!(store.try_load_policy(), Ok(Some(custom)), "try-load returns saved policy");
    }

    // PS-2: Store seam lets a caller swap the policy a daemon uses. The new
    // policy is loaded; the daemon then respects the new thresholds.
    #[test]
    fn ps2_store_seam_policy_swap() {
        let mut store = InMemoryDreamingPolicyStore::new(None);
        // Seed with a strict policy (min_attempts = 100 so nothing proposes).
        let strict = DreamingPolicy {
            min_success_rate: 0.6,
            min_confidence: 0.7,
            min_attempts: 100,
            tick_interval_ms: 30_000,
            event_observation_threshold: 1,
            ..DreamingPolicy::default()
        };
        store.save_policy(strict);
        // Load it and verify the gate is strict.
        // 9 windows → coRecallCount(a,b)=9. Strict policy: min_attempts=100 → blocked.
        let loaded = store.try_load_policy().unwrap().unwrap_or_default();
        let mut daemon = DreamingDaemon::new(loaded);
        let nine_windows: Vec<Vec<String>> = (0..9).map(|_| window(&["a", "b"])).collect();
        let reader1 = FakeReaderMut::new(
            vec![trace("a", true), trace("b", true)],
            vec![nine_windows.clone()],
            vec![],
        );
        let mut sink = RecordingSink::default();
        let report = daemon.run_cycle(1_000_000.0, "test-cycle", &reader1, &RecallTraceRewardSource, &mut sink);
        // coRecallCount(a,b)=9 after drain; 9 < 100 → nothing proposes.
        assert!(report.dreamed_tunnel_pairs.is_empty(), "strict policy blocks the pair");

        // Swap to a lenient policy via the store.
        let lenient = DreamingPolicy::default(); // min_attempts = 3
        store.save_policy(lenient);
        let loaded2 = store.try_load_policy().unwrap().unwrap_or_default();
        let mut daemon2 = DreamingDaemon::new(loaded2);
        // New reader — 9 fresh windows so coRecallCount starts at 0 for daemon2.
        let reader2 = FakeReaderMut::new(
            vec![trace("a", true), trace("b", true)],
            vec![nine_windows],
            vec![],
        );
        let mut sink2 = RecordingSink::default();
        let report2 = daemon2.run_cycle(1_000_000.0, "test-cycle", &reader2, &RecallTraceRewardSource, &mut sink2);
        // coRecallCount(a,b)=9 after drain; 9 >= 3 → proposes.
        assert_eq!(report2.dreamed_tunnel_pairs, vec![ab_pair()], "lenient policy allows the pair");
    }

    // RS-1: RecallTraceRewardSource.kind() returns RewardSourceKind::RecallTrace.
    #[test]
    fn rs1_recall_trace_reward_source_kind() {
        let source = RecallTraceRewardSource;
        assert_eq!(source.kind(), RewardSourceKind::RecallTrace);
    }

    // RS-2: Reward values: used → 1.0, unused → 0.0.
    #[test]
    fn rs2_recall_trace_reward_values() {
        let source = RecallTraceRewardSource;
        let used = RecallTraceItem { target: "t".to_string(), used: true };
        let unused = RecallTraceItem { target: "t".to_string(), used: false };
        assert_eq!(source.reward(&used), 1.0);
        assert_eq!(source.reward(&unused), 0.0);
    }

    // RS-3: ExplicitDiaryRewardSource returns explicit reward for known target.
    #[test]
    fn rs3_explicit_diary_reward_source_known_target() {
        let mut map = std::collections::BTreeMap::new();
        map.insert("drawer-A".to_string(), 0.9_f32);
        let src = ExplicitDiaryRewardSource::new(map);
        assert_eq!(src.kind(), RewardSourceKind::ExplicitDiaryReward);
        let item = RecallTraceItem { target: "drawer-A".to_string(), used: false };
        assert!((src.reward(&item) - 0.9).abs() < 1e-6, "explicit reward must be returned");
    }

    // RS-4: ExplicitDiaryRewardSource falls back to RecallTraceRewardSource for
    // unknown target.
    #[test]
    fn rs4_explicit_diary_reward_source_unknown_target_fallback() {
        let map = std::collections::BTreeMap::new(); // empty — no explicit rewards
        let src = ExplicitDiaryRewardSource::new(map);
        // used=true → fallback (RecallTrace) returns 1.0
        let used = RecallTraceItem { target: "drawer-B".to_string(), used: true };
        assert_eq!(src.reward(&used), 1.0);
        // used=false → fallback returns 0.0
        let unused = RecallTraceItem { target: "drawer-B".to_string(), used: false };
        assert_eq!(src.reward(&unused), 0.0);
    }

    // RS-5: explicit reward overrides trace-based used=true (precedence rule).
    #[test]
    fn rs5_explicit_overrides_trace_signal() {
        let mut map = std::collections::BTreeMap::new();
        map.insert("drawer-C".to_string(), 0.2_f32);
        let src = ExplicitDiaryRewardSource::new(map);
        // used=true would yield 1.0 via trace, but explicit is 0.2.
        let item = RecallTraceItem { target: "drawer-C".to_string(), used: true };
        assert!(
            (src.reward(&item) - 0.2).abs() < 1e-6,
            "explicit must override trace-derived 1.0"
        );
    }

    // DC-4: per-target reward keeps the strongest signal — a target used in
    // one trace and ignored in another reduces to 1.0 (used wins via max).
    #[test]
    fn dc4_reward_keeps_strongest_per_target() {
        let reader = FakeReaderMut::with_traces(vec![trace("r1", false), trace("r1", true)]);
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let report = d.run_cycle(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert_eq!(report.reward_by_target["r1"], 1.0);
        assert_eq!(report.candidates_considered, 0);
        assert_eq!(report.proposals_emitted.len(), 0);
    }

    // ─── Pump cadence tests ───

    // PC-D1: first pump call always fires regardless of interval (no prior
    // fire timestamp).
    #[test]
    fn pc_d1_pump_first_call_always_fires() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        // tick_interval_ms = 30_000 (30 s). At t=0 there is no prior fire,
        // so the call fires unconditionally.
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let result = d.pump(0.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(result.is_some(), "first pump call must always fire");
    }

    // PC-D2: a call before the interval has elapsed returns None (no-fire).
    #[test]
    fn pc_d2_pump_skips_before_interval() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy { tick_interval_ms: 30_000, ..DreamingPolicy::default() });
        // Realistic base instant (t0 = 1_800_000_000) so the post-cycle
        // bandit re-selection is conformant with the timer-mode base — the seed
        // keeps the trigger mode on .timer, so this exercises the interval gate
        // (not an incidental mode flip). The first call fires (no prior tick).
        let first = d.pump(1_800_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(first.is_some(), "first call must fire");
        // Second call 29 s later — interval (30 s) has not elapsed.
        let before = d.pump(1_800_000_029.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(before.is_none(), "call before interval must return None");
    }

    // BANDIT-1: a cycle wires the Thompson-Sampling bandit — it observes the
    // selected arm's reward and re-selects the trigger mode, so the bandit state
    // advances each cycle.
    #[test]
    fn bandit_1_cycle_observes_and_reselects() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        let before = d.current_bandit();
        let _ = d.run_cycle(1_800_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        let after = d.current_bandit();
        assert_ne!(before, after, "a cycle must advance the bandit (observe + re-select)");

        // The bandit restores verbatim — a restart resumes the learned posterior.
        let mut restored = DreamingDaemon::new(DreamingPolicy::default());
        restored.set_bandit(after.clone());
        assert_eq!(restored.current_bandit(), after);
    }

    // PC-D3: a call at exactly the interval boundary fires.
    #[test]
    fn pc_d3_pump_fires_at_interval() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy { tick_interval_ms: 30_000, ..DreamingPolicy::default() });
        // Realistic base instant (t0 = 1_800_000_000) so the post-cycle
        // bandit re-selection keeps the trigger mode on .timer (conformant with
        // timer-mode test) — this then exercises the interval boundary, not a mode flip.
        let _ = d.pump(1_800_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        // Call 30 s later — exactly at the interval boundary.
        let at_boundary = d.pump(1_800_000_030.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(at_boundary.is_some(), "call at interval boundary must fire");
    }

    // ─── Trigger-source tests───────────────────────────

    // Timer mode: pump fires on cadence; pump_on_event returns None
    // even when observation count is above threshold.
    #[test]
    fn timer_mode_fires_on_cadence_not_on_event() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default()); // trigger_mode = Timer

        // Realistic base instant matching the timer-mode test (t0 = 1_800_000_000) so the
        // post-cycle bandit re-selection is conformant — the seed keeps the mode
        // on .timer, so the event path stays inactive as the test asserts.
        let t0 = 1_800_000_000.0;
        // First pump always fires in timer mode (no prior timer tick).
        let first = d.pump(t0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(first.is_some(), ".timer: first pump must fire");

        // pump_on_event must return None regardless of observation count —
        // the event path is inactive in timer mode.
        let event_result = d.pump_on_event(100, 1.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(event_result.is_none(), ".timer: pump_on_event must return None (event path inactive)");

        let second = d.pump(t0 + 300.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(second.is_some(), ".timer: pump fires after interval");
    }

    // Event mode: pump_on_event fires when observation count meets
    // threshold; pump returns None (timer path inactive).
    #[test]
    fn event_mode_fires_on_event_not_on_timer() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        // Threshold = 2; trigger mode = Event.
        let policy = DreamingPolicy { event_observation_threshold: 2, ..DreamingPolicy::default() };
        let mut d = DreamingDaemon::with_trigger_mode(policy, DreamingTriggerMode::Event);

        // pump must return None — timer path is inactive in event mode.
        // The first pump would normally fire (no prior timer tick), but event
        // mode overrides that.
        let timer_result = d.pump(0.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(timer_result.is_none(), ".event: pump must return None (timer path inactive)");

        // pump_on_event below threshold returns None.
        let below = d.pump_on_event(1, 0.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(below.is_none(), ".event: pump_on_event below threshold must return None");

        // pump_on_event at threshold fires.
        let at = d.pump_on_event(2, 0.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(at.is_some(), ".event: pump_on_event at threshold must fire");

        // pump_on_event above threshold fires.
        let above = d.pump_on_event(5, 1.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(above.is_some(), ".event: pump_on_event above threshold must fire");
    }

    // Hybrid mode: both pump (timer) AND pump_on_event (event) are
    // active independently. Event fires do not reset the timer countdown.
    #[test]
    fn hybrid_mode_fires_on_both_timer_and_event_independently() {
        let reader = FakeReaderMut::empty();
        let mut sink = RecordingSink::default();
        // threshold = 1, interval = 30 s; trigger mode = Hybrid.
        let policy = DreamingPolicy {
            tick_interval_ms: 30_000,
            event_observation_threshold: 1,
            ..DreamingPolicy::default()
        };
        let mut d = DreamingDaemon::with_trigger_mode(policy, DreamingTriggerMode::Hybrid);

        // Timer path: first pump fires (no prior timer tick).
        let timer_fire = d.pump(0.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(timer_fire.is_some(), ".hybrid: first pump (timer) must fire");

        // Timer not due yet (t=1 < 30).
        let timer_blocked = d.pump(1.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(timer_blocked.is_none(), ".hybrid: pump returns None before interval elapses");

        // Event path fires independently of the timer.
        let event_fire = d.pump_on_event(1, 1.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(event_fire.is_some(), ".hybrid: pump_on_event must fire independently of timer");

        // Event fire did NOT reset the timer; timer fires at t=30 (30 s after t=0).
        let timer_second = d.pump(30.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink);
        assert!(timer_second.is_some(), ".hybrid: pump fires after interval (event fire did not reset timer)");
    }

    // event_observation_threshold round-trips through the policy store.
    #[test]
    fn event_observation_threshold_round_trips() {
        let mut store = InMemoryDreamingPolicyStore::new(None);
        let custom = DreamingPolicy {
            event_observation_threshold: 7,
            ..DreamingPolicy::default()
        };
        store.save_policy(custom);
        let loaded = store.try_load_policy().unwrap().unwrap();
        assert_eq!(loaded.event_observation_threshold, 7, "event_observation_threshold must round-trip");
    }

    // ─── Auto-reindex tests ─────────────────
    // Tests for the CorpusGrowthProbe seam and the auto-reindex gate in
    // `run_cycle_with_probe`. Covers AR-1 through AR-8.

    fn empty_reader() -> FakeReaderMut {
        FakeReaderMut::empty()
    }

    // The auto-reindex gate fires on VOCABULARY growth:
    // trigger = max(floor, ceil(fraction × baseline)). Most tests use small
    // vocabularies where the floor dominates; ar7 exercises the fraction path.

    // AR-1: First cycle establishes baseline without firing reindex.
    #[test]
    fn ar1_first_cycle_establishes_baseline_without_reindex() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe::new(10);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());

        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        assert_eq!(probe.reindex_calls.len(), 0, "first cycle must not trigger reindex");
        // Baseline was read (probe.vocab was consulted) and stored internally.
        // We verify it indirectly via AR-2 (no reindex below the floor from this baseline).
    }

    // AR-2: Vocab growth below the floor — reindex must NOT fire.
    #[test]
    fn ar2_below_floor_no_reindex() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        // floor = 25; start at vocab 10.
        let mut probe = InMemoryCorpusGrowthProbe::new(10);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        // d.reindex_vocab_growth_floor is already AUTO_REINDEX_VOCAB_GROWTH_FLOOR (25).

        // Cycle 1: baseline = 10.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Grow by 24 (below the floor 25; fraction 10%×10=1 is dominated).
        probe.vocab = 34;
        d.run_cycle_with_probe(1_030_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        assert_eq!(probe.reindex_calls.len(), 0, "vocab growth of 24 (< 25) must not trigger reindex");
    }

    // AR-3: Vocab growth at the floor triggers reindex; timestamp is the cycle's now.
    #[test]
    fn ar3_at_floor_reindex_fires() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe::new(10);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_floor(25);

        // Cycle 1: baseline = 10.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Grow by exactly 25 (10 + 25 = 35).
        probe.vocab = 35;
        let t1 = 1_060_000.0_f64;
        d.run_cycle_with_probe(t1, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        assert_eq!(probe.reindex_calls.len(), 1, "growth == floor must trigger reindex");
        assert!((probe.reindex_calls[0] - t1).abs() < 1e-6, "reindex must receive cycle's now");
    }

    // AR-3b: After reindex, baseline advances; sub-floor growth does not re-fire.
    #[test]
    fn ar3b_baseline_advances_after_reindex() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe::new(10);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_floor(25);

        // Cycle 1: baseline = 10.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Grow to 35 (delta 25 == floor): reindex fires, baseline advances to 35.
        probe.vocab = 35;
        d.run_cycle_with_probe(1_060_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 1, "reindex must fire on first floor crossing");

        // Grow by 5 more (35 → 40): trigger = max(25, ceil(35×0.1)=4) = 25; 5 < 25, no reindex.
        probe.vocab = 40;
        d.run_cycle_with_probe(1_120_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 1, "sub-floor growth after baseline advance must not re-fire");
    }

    // AR-4: No probe → no auto-reindex; daemon runs normally.
    #[test]
    fn ar4_no_probe_no_reindex() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut d = DreamingDaemon::new(DreamingPolicy::default());

        // Pass None for probe — must not panic and must produce a valid report.
        let report = d.run_cycle_with_probe::<_, _, _, InMemoryCorpusGrowthProbe>(
            1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, None,
        );
        assert_eq!(report.candidates_considered, 0);
    }

    // AR-5: Two successive growth windows both fire independently.
    #[test]
    fn ar5_two_successive_windows_fire() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe::new(0);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_floor(10); // small floor for this test

        // Cycle 1: baseline = 0.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // First window: grow by 10 → reindex, baseline → 10.
        probe.vocab = 10;
        d.run_cycle_with_probe(1_030_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 1, "first floor crossing must fire");

        // Second window: grow by 10 more (10 → 20); trigger = max(10, ceil(10×0.1)=1)
        // = 10 → reindex, baseline → 20.
        probe.vocab = 20;
        d.run_cycle_with_probe(1_060_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 2, "second floor crossing must fire independently");
    }

    // AR-6: An incomplete reindex is non-fatal; its baseline does not advance.
    #[test]
    fn ar6_reindex_error_is_non_fatal() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe { vocab: 10, degraded_on_reindex: true, ..Default::default() };
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_floor(1); // fire immediately after first cycle

        // Cycle 1: baseline = 10.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Grow by 1 (floor = 1): reindex called but degraded_on_reindex suppresses it.
        probe.vocab = 11;
        let report = d.run_cycle_with_probe(1_030_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Must not panic. Report is valid.
        assert_eq!(report.candidates_considered, 0);
        // reindex_calls is empty because degraded_on_reindex suppresses the call.
        assert_eq!(probe.reindex_calls.len(), 0, "degraded_on_reindex suppresses the call record");
    }

    // AR-7: At a large baseline the proportional fraction dominates the floor.
    #[test]
    fn ar7_fraction_dominates_at_large_baseline() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe::new(1000);
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_fraction(0.10); // 10% of 1000 = 100
        d.set_reindex_vocab_growth_floor(25);

        // Cycle 1: baseline = 1000.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Grow by 60 (above the floor 25 but below the fractional 100): no fire.
        probe.vocab = 1060;
        d.run_cycle_with_probe(1_030_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 0, "+60 is below the fractional trigger (100)");

        // Grow to +100 from baseline: meets the fractional trigger.
        probe.vocab = 1100;
        d.run_cycle_with_probe(1_060_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 1, "+100 meets the fractional trigger (10% of 1000)");
    }

    // AR-8: a FAILED reindex does not advance the baseline, so the gate re-fires
    // next cycle (retry).
    #[test]
    fn ar8_failed_reindex_retries_next_cycle() {
        let reader = empty_reader();
        let mut sink = RecordingSink::default();
        let mut probe = InMemoryCorpusGrowthProbe { vocab: 10, degraded_on_reindex: true, ..Default::default() };
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.set_reindex_vocab_growth_floor(1);

        // Cycle 1: baseline = 10.
        d.run_cycle_with_probe(1_000_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));

        // Cycle 2: grow to 12 (delta 2 >= floor 1) → fires but FAILS. Because the
        // baseline is NOT advanced on failure, it stays at 10.
        probe.vocab = 12;
        d.run_cycle_with_probe(1_030_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(probe.reindex_calls.len(), 0, "failed reindex records nothing");

        // Cycle 3: same vocab (12), now succeeding. If the baseline had advanced on
        // the cycle-2 failure (to 12), delta would be 0 and the gate would NOT fire.
        // Because it did NOT advance, delta is 12-10=2 >= 1 → retry fires now.
        probe.degraded_on_reindex = false;
        d.run_cycle_with_probe(1_060_000.0, "test-cycle", &reader, &RecallTraceRewardSource, &mut sink, Some(&mut probe));
        assert_eq!(
            probe.reindex_calls.len(), 1,
            "failed reindex must not advance the baseline — the retry fires next cycle"
        );
    }

    // ── Co-recall counts store ───────────────────────────────────────────────

    // CR-1: increment semantics — N bumps of the same pair → count N;
    // starting count is 0 (absent pair).
    #[test]
    fn cr1_bump_increments_and_absent_returns_zero() {
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        assert_eq!(d.co_recall_count("a", "b"), 0, "absent pair returns 0");
        d.bump_co_recall("a", "b", 0.0);
        assert_eq!(d.co_recall_count("a", "b"), 1);
        d.bump_co_recall("a", "b", 0.0);
        assert_eq!(d.co_recall_count("a", "b"), 2);
        d.bump_co_recall("a", "b", 0.0);
        assert_eq!(d.co_recall_count("a", "b"), 3);
    }

    // CR-2: canonical key order-independence — bump(a, b) is readable as
    // co_recall_count(b, a) (the canonical key is the same regardless of
    // which endpoint is supplied first).
    #[test]
    fn cr2_order_independent_key() {
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.bump_co_recall("alpha", "beta", 0.0);
        // Reading with reversed order must return the same count.
        assert_eq!(
            d.co_recall_count("beta", "alpha"), 1,
            "co_recall_count must be order-independent"
        );
        // Both orderings also bump the same counter.
        d.bump_co_recall("beta", "alpha", 0.0);
        assert_eq!(d.co_recall_count("alpha", "beta"), 2);
    }

    // CR-3: distinct pairs are independent — bumping (a, b) does not affect
    // (a, c) or any other pair.
    #[test]
    fn cr3_distinct_pairs_are_independent() {
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.bump_co_recall("x", "y", 0.0);
        d.bump_co_recall("x", "y", 0.0);
        d.bump_co_recall("x", "z", 0.0);
        assert_eq!(d.co_recall_count("x", "y"), 2);
        assert_eq!(d.co_recall_count("x", "z"), 1);
        assert_eq!(d.co_recall_count("y", "z"), 0, "unseen pair returns 0");
    }

    // CR-4 (the anti-inert / persistence round-trip test): bump several pairs
    // to distinct counts → take a daemon_state() snapshot → construct a FRESH
    // daemon and restore_state() from it → assert every co_recall_count is
    // preserved exactly.
    //
    // This test fails if a field is added to the daemon but not threaded through
    // daemon_state()/restore_state().
    #[test]
    fn cr4_persistence_round_trip() {
        let mut original = DreamingDaemon::new(DreamingPolicy::default());
        original.bump_co_recall("a", "b", 0.0); // → 1
        original.bump_co_recall("a", "b", 0.0); // → 2
        original.bump_co_recall("a", "b", 0.0); // → 3
        original.bump_co_recall("c", "d", 0.0); // → 1
        original.bump_co_recall("d", "c", 0.0); // → 2 (same canonical key "c|d")
        original.bump_co_recall("m", "z", 0.0); // → 1

        // Snapshot — the same DreamingDaemonState the governor persists.
        let snapshot = original.daemon_state();

        // A fresh daemon has zero counts; after restore_state it must carry
        // the snapshotted counts.
        let mut restored = DreamingDaemon::new(DreamingPolicy::default());
        assert_eq!(restored.co_recall_count("a", "b"), 0, "fresh daemon starts at 0");
        restored.restore_state(snapshot);

        assert_eq!(restored.co_recall_count("a", "b"), 3, "a|b must be 3 after restore");
        assert_eq!(restored.co_recall_count("c", "d"), 2, "c|d must be 2 after restore");
        assert_eq!(restored.co_recall_count("m", "z"), 1, "m|z must be 1 after restore");
        assert_eq!(restored.co_recall_count("x", "y"), 0, "unseen pair still 0 after restore");
    }

    // CR-5: key format — the canonical pair key produced by
    // bump_co_recall / co_recall_count must match candidate_key exactly,
    // so the co-recall store and the proposed_keys/consolidated maps share
    // one key format. Assert the key string for a known pair so format
    // drift is detectable.
    #[test]
    fn cr5_key_format_matches_candidate_key() {
        let mut d = DreamingDaemon::new(DreamingPolicy::default());
        d.bump_co_recall("omega", "alpha", 0.0);
        // "alpha" < "omega" lexicographically → canonical key is "alpha|omega".
        let expected_key = candidate_key("omega", "alpha");
        assert_eq!(expected_key, "alpha|omega");
        // The store must hold exactly one entry under that key.
        let state = d.daemon_state();
        assert!(
            state.co_recall_counts.contains_key("alpha|omega"),
            "state must use the canonical key format 'min|max'"
        );
        assert_eq!(state.co_recall_counts["alpha|omega"], 1);
    }

    // CR-6: forward-compat decode — persisted DreamingDaemonState written
    // before co_recall_counts existed must still deserialize, with the
    // missing field defaulting to an empty map rather than failing the whole
    // decode (so a version upgrade preserves the rest of the daemon state).
    // This is the cross-version "old data still loads" guard. Without the
    // `#[serde(default)]` on the field this test fails with a missing-field
    // error.
    #[test]
    fn cr6_pre_t7_state_decodes_with_empty_counts() {
        // A DreamingDaemonState JSON with NO `co_recall_counts` key (the
        // shape persisted before co_recall_counts existed).
        let pre_t7 = r#"{
            "last_timer_fire_epoch_secs": null,
            "proposed_keys": ["alpha|beta"],
            "last_reindex_vocab": -1,
            "consolidated": {"alpha|beta": 0.8},
            "cycle_count": 4
        }"#;
        let state: DreamingDaemonState =
            serde_json::from_str(pre_t7).expect("pre-T7 state must still decode");
        assert!(
            state.co_recall_counts.is_empty(),
            "missing co_recall_counts defaults to empty"
        );
        // The pre-existing fields survive intact.
        assert_eq!(state.cycle_count, 4);
        assert_eq!(state.consolidated["alpha|beta"], 0.8);
        assert_eq!(state.proposed_keys, vec!["alpha|beta".to_string()]);
    }

    // ── THETA-gate basis-retrain hook tests ────────────────────────────────────
    //
    // Covers:
    //   TR-1: gate fires → hook invoked exactly once (consolidation path).
    //   TR-2: gate fires → hook invoked exactly once (early-return / no-data path).
    //   TR-4: hook failure (false return) is non-fatal — cycle result is returned.
    //   TR-5: hook receives the same now_epoch_secs passed to run_theta_cycle_with_hook.
    //
    // Timing is deterministic: `now_epoch_secs` is injected. The
    // InMemoryThetaBasisRetrainHook records calls without touching a live corpus.

    /// Helper: two RecallTraceItems both used, so the used-set has 2 entries
    /// and THETA proceeds to the consolidation path (not the early-return path).
    fn two_used_theta_traces() -> Vec<RecallTraceItem> {
        vec![
            trace("drawer-A", true),
            trace("drawer-B", true),
        ]
    }

    /// TR-1: consolidation path (2 used drawers) fires hook exactly once.
    #[test]
    fn tr1_hook_invoked_once_on_consolidation_path() {
        let reader = FakeReaderMut::with_traces(two_used_theta_traces());
        let mut sink = RecordingSink::default();
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut hook = InMemoryThetaBasisRetrainHook::new();
        let now = 1_000_000.0_f64;

        daemon.run_theta_cycle_with_hook(now, &reader, &mut sink, Some(&mut hook));

        assert_eq!(hook.retrain_calls.len(), 1, "hook must fire exactly once per THETA cycle");
    }

    /// TR-2: early-return / no-data path (0 used drawers) also fires hook once.
    #[test]
    fn tr2_hook_invoked_once_on_early_return_path() {
        // Empty trace list → no used drawers → usedSet.count < 2 → early return (None).
        let reader = FakeReaderMut::with_traces(vec![]);
        let mut sink = RecordingSink::default();
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut hook = InMemoryThetaBasisRetrainHook::new();
        let now = 2_000_000.0_f64;

        let result = daemon.run_theta_cycle_with_hook(now, &reader, &mut sink, Some(&mut hook));
        assert!(result.is_none(), "early-return path must return None");
        assert_eq!(hook.retrain_calls.len(), 1, "hook must still fire on early-return path");
    }

    /// TR-4: hook failure (false return) is non-fatal — cycle result is returned normally.
    #[test]
    fn tr4_hook_failure_is_non_fatal() {
        let reader = FakeReaderMut::with_traces(two_used_theta_traces());
        let mut sink = RecordingSink::default();
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut hook = InMemoryThetaBasisRetrainHook::degraded();
        let now = 4_000_000.0_f64;

        // Must not panic when the hook returns Ok(false) (incomplete retrain).
        // The cycle result (Some or None) is still returned.
        let _ = daemon.run_theta_cycle_with_hook(now, &reader, &mut sink, Some(&mut hook));

        // The degraded hook records no successful retrain.
        assert_eq!(hook.retrain_calls.len(), 0, "degraded hook must record no successful calls");
    }

    /// TR-5: hook receives the exact now_epoch_secs timestamp from the caller.
    #[test]
    fn tr5_hook_receives_now_timestamp() {
        let reader = FakeReaderMut::with_traces(two_used_theta_traces());
        let mut sink = RecordingSink::default();
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut hook = InMemoryThetaBasisRetrainHook::new();
        let now = 5_000_000.0_f64;

        daemon.run_theta_cycle_with_hook(now, &reader, &mut sink, Some(&mut hook));

        assert_eq!(hook.retrain_calls.first(), Some(&now),
            "hook must receive the injected now_epoch_secs");
    }

    // ─── theta_retrain_warranted / advance_reindex_vocab unit tests ────────────
    //
    // Pure method tests — no reader, sink, or hook infrastructure needed.
    // These pin the drift gate logic (CORPUS-SCOPE-01 § 4).

    /// Sentinel path: first-ever call (last_reindex_vocab == -1) always
    /// returns true regardless of live_vocab magnitude.
    #[test]
    fn theta_retrain_sentinel_always_warranted() {
        let daemon = DreamingDaemon::new(DreamingPolicy::default());
        // Sentinel value (-1) must fire immediately, even with a large corpus.
        assert!(
            daemon.theta_retrain_warranted(1_000),
            "sentinel (last_reindex_vocab == -1) must always return true"
        );
        assert!(
            daemon.theta_retrain_warranted(0),
            "sentinel must return true even when live_vocab == 0"
        );
    }

    /// After advancing the baseline, sub-floor growth returns false.
    #[test]
    fn theta_retrain_below_floor_returns_false() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        daemon.advance_reindex_vocab(100);

        // Growth of 20 is below max(25, ceil(100 × 0.10)=10) = 25 → defer.
        assert!(
            !daemon.theta_retrain_warranted(120),
            "growth of 20 (< floor 25) must not warrant a retrain"
        );
    }

    /// Growth exactly at the trigger threshold returns true.
    #[test]
    fn theta_retrain_at_threshold_returns_true() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        // Baseline = 100; trigger = max(25, ceil(100 × 0.10)=10) = 25.
        daemon.advance_reindex_vocab(100);

        // live_vocab = 100 + 25 = 125: delta == trigger → warranted.
        assert!(
            daemon.theta_retrain_warranted(125),
            "growth equal to the trigger threshold must return true"
        );
    }

    /// advance_reindex_vocab shifts the baseline so the next check
    /// measures delta from the new level, not the original.
    #[test]
    fn theta_retrain_advance_shifts_baseline() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        // Cycle 1: advance from sentinel to 100.
        daemon.advance_reindex_vocab(100);

        // Grow by 25 → trigger fires; advance baseline to 125.
        assert!(daemon.theta_retrain_warranted(125), "pre-condition: growth warranted at 125");
        daemon.advance_reindex_vocab(125);

        // From baseline 125, delta = 10 (vocab=135) < trigger 25 → defer.
        // If baseline did NOT advance (stuck at 100), delta = 35 → fires (wrong).
        assert!(
            !daemon.theta_retrain_warranted(135),
            "after advancing baseline to 125, growth of 10 (135-125) must defer"
        );
    }

    /// The proportional fraction dominates the floor at a large baseline.
    /// At baseline 1000, fraction 0.10 × 1000 = 100, which exceeds floor 25.
    /// Growth of 99 must defer; growth of 100 must trigger.
    #[test]
    fn theta_retrain_fraction_dominates_at_large_baseline() {
        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        daemon.advance_reindex_vocab(1_000);
        // trigger = max(25, ceil(1000 × 0.10)=100) = 100.
        assert!(
            !daemon.theta_retrain_warranted(1_099),
            "growth of 99 (< fraction-trigger 100) must not warrant retrain"
        );
        assert!(
            daemon.theta_retrain_warranted(1_100),
            "growth of 100 (== fraction-trigger 100) must warrant retrain"
        );
    }

    // ── REM-BETA compact + reclaim ─────────────────────────────────
    //
    // REM-BETA compact + reclaim. Verifies that:
    //   a) run_beta_cycle_with_hnsw calls compact_float_index_tombstones.
    //   b) run_beta_cycle_with_hnsw calls reclaim_superseded_generations
    //      (an unwired reclaim is invisible without this assertion).
    //   c) Both calls receive the injected now_epoch_secs timestamp.
    //
    // Uses InMemoryHNSWGraphMaintenance — no live VectorStore required.

    #[test]
    fn n4_beta_compact_and_reclaim_both_fire() {
        use crate::hnsw_graph_maintenance::InMemoryHNSWGraphMaintenance;

        let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
        let mut hnsw = InMemoryHNSWGraphMaintenance::new();
        let ts = 1_755_000_000.0_f64;

        // Pre-condition: no calls yet.
        assert!(hnsw.compact_calls.is_empty(), "compact_calls must be empty before BETA");
        assert!(hnsw.reclaim_calls.is_empty(), "reclaim_calls must be empty before BETA");

        // Fire REM-BETA with the HNSW seam wired.
        let _report = daemon.run_beta_cycle_with_hnsw(ts, Some(&mut hnsw));

        // Reclaim fires exactly once with the injected ts in every build; the
        // tombstone compaction runs on every BETA cycle.
        {
            assert_eq!(hnsw.compact_calls.len(), 1, "compact must fire once per BETA cycle");
            assert_eq!(
                hnsw.compact_calls[0], ts,
                "compact_float_index_tombstones must receive the injected timestamp"
            );
        }
        assert_eq!(hnsw.reclaim_calls.len(), 1, "reclaim must fire once per BETA cycle");
        assert_eq!(
            hnsw.reclaim_calls[0], ts,
            "reclaim_superseded_generations must receive the injected timestamp"
        );
    }

}
