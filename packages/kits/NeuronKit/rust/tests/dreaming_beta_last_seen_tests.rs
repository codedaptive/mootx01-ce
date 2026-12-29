// codechi:test zit
use neuron_kit::dreaming_cycle::{
    DreamingDaemon, DreamingDaemonState, DreamingDiaryEntry, DreamingPolicy,
    DreamingPolicyStore, DreamingProposalSink, DreamingSubstrateReader,
    InMemoryDreamingPolicyStore, ProposeFrameOut, RecallTraceItem,
    RecallTraceRewardSource, TunnelLink,
};

const T0: f64 = 1_700_000_000.0;

fn legacy_daemon() -> DreamingDaemon {
    let state: DreamingDaemonState = serde_json::from_str(r#"{
        "last_timer_fire_epoch_secs": null,
        "proposed_keys": [],
        "last_reindex_vocab": -1,
        "consolidated": {"a|b": 0.3},
        "cycle_count": 0,
        "co_recall_counts": {"a|b": 1}
    }"#).unwrap();
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    daemon.restore_state(state);
    daemon
}

#[test]
fn unseen_past_window_dropped_from_both_maps() {
    let mut daemon = legacy_daemon();
    daemon.run_beta_cycle(T0);
    daemon.run_beta_cycle(T0 + 30.0 * 86_400.0);
    let state = daemon.daemon_state();
    assert!(!state.consolidated.contains_key("a|b"), "stale consolidated entry must be dropped");
    assert!(!state.co_recall_counts.contains_key("a|b"), "stale count must be dropped");
    assert!(!state.last_co_recalled_epoch_secs.contains_key("a|b"));
}

#[test]
fn restored_entries_pruned_one_window_after_first_cycle() {
    let mut daemon = legacy_daemon();
    daemon.run_beta_cycle(T0);
    assert!(daemon.daemon_state().consolidated.contains_key("a|b"));
    daemon.run_beta_cycle(T0 + 30.0 * 86_400.0);
    let state = daemon.daemon_state();
    assert!(!state.consolidated.contains_key("a|b"), "restored entry must expire after its first cycle");
    assert!(!state.co_recall_counts.contains_key("a|b"), "restored count must expire with its entry");
    assert!(!state.last_co_recalled_epoch_secs.contains_key("a|b"));
}

fn timed_daemon(confidence: f32, attempts: u64, last_seen: f64) -> DreamingDaemon {
    let mut daemon = legacy_daemon();
    let mut state = daemon.daemon_state();
    state.consolidated.insert("a|b".into(), confidence);
    state.co_recall_counts.insert("a|b".into(), attempts);
    state.last_co_recalled_epoch_secs.insert("a|b".into(), last_seen);
    daemon.restore_state(state);
    daemon
}

struct Reader {
    windows: Vec<Vec<String>>,
    traces: Vec<RecallTraceItem>,
}

impl DreamingSubstrateReader for Reader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> { self.traces.clone() }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> { self.windows.clone() }
    fn existing_tunnels(&self) -> Vec<TunnelLink> { vec![] }
}

struct Sink;
impl DreamingProposalSink for Sink {
    fn propose(&mut self, _: ProposeFrameOut) {}
    fn record_cycle_diary(&mut self, _: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _: &str) {}
}

#[test]
fn seen_within_window_kept() {
    let mut daemon = timed_daemon(0.3, 1, T0);
    daemon.run_beta_cycle(T0 + 1_209_599.0);
    let state = daemon.daemon_state();
    assert_eq!(state.consolidated.get("a|b"), Some(&0.3));
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&1));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
}

#[test]
fn entry_exactly_window_old_kept() {
    let mut daemon = timed_daemon(0.3, 1, T0);
    daemon.run_beta_cycle(T0 + 1_209_600.0);
    let state = daemon.daemon_state();
    assert_eq!(state.consolidated.get("a|b"), Some(&0.3));
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&1));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
}

#[test]
fn confident_pair_kept_though_unseen() {
    let mut daemon = timed_daemon(0.7, 3, T0);
    daemon.run_beta_cycle(T0 + 1_209_601.0);
    let state = daemon.daemon_state();
    assert_eq!(state.consolidated.get("a|b"), Some(&0.7));
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&3));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
}

#[test]
fn high_confidence_below_min_attempts_dropped() {
    let mut daemon = timed_daemon(0.9, 2, T0);
    daemon.run_beta_cycle(T0 + 1_209_601.0);
    let state = daemon.daemon_state();
    assert!(!state.consolidated.contains_key("a|b"));
    assert!(!state.co_recall_counts.contains_key("a|b"));
    assert!(!state.last_co_recalled_epoch_secs.contains_key("a|b"));

    let mut daemon = timed_daemon(0.3, 3, T0);
    daemon.run_beta_cycle(T0 + 1_209_601.0);
    let state = daemon.daemon_state();
    assert!(!state.consolidated.contains_key("a|b"));
    assert!(!state.co_recall_counts.contains_key("a|b"));
    assert!(!state.last_co_recalled_epoch_secs.contains_key("a|b"));
}

#[test]
fn legacy_state_decodes_with_empty_last_seen() {
    let state = legacy_daemon().daemon_state();
    assert!(state.last_co_recalled_epoch_secs.is_empty());
    assert_eq!(state.consolidated.get("a|b"), Some(&0.3));
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&1));
}

#[test]
fn legacy_policy_decodes_with_default_window() {
    let policy: DreamingPolicy = serde_json::from_str(r#"{
        "min_success_rate": 0.4,
        "min_confidence": 0.8,
        "min_attempts": 5,
        "tick_interval_ms": 12345,
        "event_observation_threshold": 7
    }"#).unwrap();
    assert_eq!(policy.beta_prune_window_secs, 1_209_600.0);
    assert_eq!(policy.min_success_rate, 0.4);
    assert_eq!(policy.min_confidence, 0.8);
    assert_eq!(policy.min_attempts, 5);
    assert_eq!(policy.tick_interval_ms, 12345);
    assert_eq!(policy.event_observation_threshold, 7);
}

#[test]
fn first_beta_after_load_drops_nothing_and_stamps() {
    let mut daemon = legacy_daemon();
    let mut state = daemon.daemon_state();
    state.consolidated.insert("c|d".into(), 0.4);
    state.last_co_recalled_epoch_secs.insert("c|d".into(), T0 - 1.0);
    daemon.restore_state(state);
    daemon.run_beta_cycle(T0);
    let state = daemon.daemon_state();
    assert_eq!(state.consolidated.get("a|b"), Some(&0.3));
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&1));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
    assert_eq!(state.last_co_recalled_epoch_secs.get("c|d"), Some(&(T0 - 1.0)));
}

#[test]
fn alpha_co_recall_stamps_pair_time() {
    // `run_cycle` emits dream telemetry; the read lock keeps it out of other
    // tests' Intellectus captures.
    let _guard = crate::serial::shared();
    let mut daemon = legacy_daemon();
    let mut restored = daemon.daemon_state();
    restored.consolidated.insert("f|g".into(), 0.4);
    restored.co_recall_counts.insert("h|i".into(), 1);
    daemon.restore_state(restored);
    let reader = Reader { windows: vec![vec!["d".into(), "c".into(), "e".into()]], traces: vec![] };
    daemon.run_cycle(T0, "session", &reader, &RecallTraceRewardSource, &mut Sink);
    let state = daemon.daemon_state();
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
    assert_eq!(state.last_co_recalled_epoch_secs.get("f|g"), Some(&T0));
    assert_eq!(state.last_co_recalled_epoch_secs.get("h|i"), Some(&T0));
    for key in ["c|d", "c|e", "d|e"] {
        assert_eq!(state.last_co_recalled_epoch_secs.get(key), Some(&T0));
        assert_eq!(state.co_recall_counts.get(key), Some(&1));
    }
    daemon.run_cycle(T0 + 10.0, "session", &reader, &RecallTraceRewardSource, &mut Sink);
    let state = daemon.daemon_state();
    assert_eq!(state.last_co_recalled_epoch_secs.get("c|d"), Some(&(T0 + 10.0)));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
    assert_eq!(state.co_recall_counts.get("c|d"), Some(&2));
}

#[test]
fn theta_co_recall_stamps_pair_time() {
    let _guard = crate::serial::shared();
    let mut daemon = legacy_daemon();
    let mut restored = daemon.daemon_state();
    restored.consolidated.insert("f|g".into(), 0.4);
    restored.co_recall_counts.insert("h|i".into(), 1);
    daemon.restore_state(restored);
    let reader = Reader { windows: vec![], traces: vec![
        RecallTraceItem { target: "d".into(), used: true },
        RecallTraceItem { target: "c".into(), used: true },
        RecallTraceItem { target: "e".into(), used: true },
    ] };
    daemon.run_theta_cycle(T0, &reader, &mut Sink);
    let state = daemon.daemon_state();
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
    assert_eq!(state.last_co_recalled_epoch_secs.get("f|g"), Some(&T0));
    assert_eq!(state.last_co_recalled_epoch_secs.get("h|i"), Some(&T0));
    for key in ["c|d", "c|e", "d|e"] {
        assert_eq!(state.last_co_recalled_epoch_secs.get(key), Some(&T0));
        assert_eq!(state.co_recall_counts.get(key), Some(&1));
    }
    daemon.run_theta_cycle(T0 + 10.0, &reader, &mut Sink);
    let state = daemon.daemon_state();
    assert_eq!(state.last_co_recalled_epoch_secs.get("c|d"), Some(&(T0 + 10.0)));
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&T0));
    assert_eq!(state.co_recall_counts.get("c|d"), Some(&2));
}

#[test]
fn last_seen_round_trips_through_state() {
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    daemon.bump_co_recall("b", "a", T0);
    daemon.bump_co_recall("a", "b", T0 + 10.0);
    let mut store = InMemoryDreamingPolicyStore::new(None);
    let json = serde_json::to_string(&daemon.daemon_state()).unwrap();
    store.save_daemon_state(serde_json::from_str(&json).unwrap());
    let mut restored = DreamingDaemon::new(DreamingPolicy::default());
    restored.restore_state(store.load_daemon_state().unwrap());
    let state = restored.daemon_state();
    assert_eq!(state.co_recall_counts.get("a|b"), Some(&2));
    assert_eq!(state.last_co_recalled_epoch_secs.len(), 1);
    assert_eq!(state.last_co_recalled_epoch_secs.get("a|b"), Some(&(T0 + 10.0)));
}

#[test]
fn beta_removes_timestamps_for_floor_and_orphan_pruning() {
    let state = DreamingDaemonState {
        last_timer_fire_epoch_secs: None,
        proposed_keys: vec![],
        last_reindex_vocab: -1,
        consolidated: [("a|b".into(), 0.005), ("c|d".into(), 0.3)].into(),
        cycle_count: 0,
        co_recall_counts: [("a|b".into(), 2), ("c|d".into(), 1), ("e|f".into(), 1)].into(),
        last_theta_run_epoch_secs: None,
        last_beta_run_epoch_secs: None,
        last_omega_run_epoch_secs: None,
        last_co_recalled_epoch_secs: [
            ("a|b".into(), T0),
            ("c|d".into(), T0),
            ("e|f".into(), T0),
            ("g|h".into(), T0),
        ].into(),
    };
    let mut daemon = DreamingDaemon::new(DreamingPolicy::default());
    daemon.restore_state(state);
    daemon.run_beta_cycle(T0);
    let state = daemon.daemon_state();
    assert_eq!(state.last_co_recalled_epoch_secs, [("c|d".into(), T0)].into());
    assert_eq!(state.consolidated, [("c|d".into(), 0.3)].into());
    assert_eq!(state.co_recall_counts, [("c|d".into(), 1)].into());
}

#[test]
fn default_window_is_fourteen_days() {
    assert_eq!(DreamingPolicy::default().beta_prune_window_secs, 1_209_600.0);
    let policy = DreamingPolicy { beta_prune_window_secs: 10.0, ..DreamingPolicy::default() };
    let mut daemon = DreamingDaemon::new(policy);
    daemon.restore_state(timed_daemon(0.3, 1, T0).daemon_state());
    daemon.run_beta_cycle(T0 + 11.0);
    let state = daemon.daemon_state();
    assert!(!state.consolidated.contains_key("a|b"));
    assert!(!state.co_recall_counts.contains_key("a|b"));
    assert!(!state.last_co_recalled_epoch_secs.contains_key("a|b"));
}
