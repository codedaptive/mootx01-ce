// codechi:test rit
//! REM-THETA duplicate suppression for declared and dreamed tunnels.

use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelLifecycle;
use neuron_kit::dreaming_cycle::{
    DreamingDaemon, DreamingDiaryEntry, DreamingPolicy, DreamingProposalSink,
    DreamingSubstrateReader, DreamingTunnelItem, ProposeFrameOut, RecallTraceItem, TunnelLink,
};

const T0: f64 = 1_700_000_000.0;

struct Reader {
    traces: Vec<RecallTraceItem>,
    rows: Vec<Tunnel>,
    active: Vec<DreamingTunnelItem>,
}

fn traces(a: &str, b: &str) -> Vec<RecallTraceItem> {
    vec![
        RecallTraceItem { target: a.into(), used: true },
        RecallTraceItem { target: b.into(), used: true },
    ]
}

impl Default for Reader {
    fn default() -> Self {
        Self { traces: traces("a", "b"), rows: vec![], active: vec![] }
    }
}

impl DreamingSubstrateReader for Reader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> {
        self.traces.clone()
    }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> { vec![] }
    fn existing_tunnels(&self) -> Vec<TunnelLink> { vec![] }
    fn existing_tunnel_rows(&self) -> Vec<Tunnel> { self.rows.clone() }
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> { self.active.clone() }
}

#[derive(Default)]
struct Sink {
    proposals: Vec<ProposeFrameOut>,
}

impl DreamingProposalSink for Sink {
    fn propose(&mut self, frame: ProposeFrameOut) { self.proposals.push(frame); }
    fn record_cycle_diary(&mut self, _: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _: &str) {}
}

fn policy() -> DreamingPolicy {
    DreamingPolicy { min_success_rate: 0.0, min_confidence: 0.0, min_attempts: 1, ..DreamingPolicy::default() }
}

fn tunnel(a: &str, b: &str) -> Tunnel {
    let mut row = Tunnel::new(
        "T1".into(), "wing".into(), "room".into(), "wing".into(), "room".into(),
        "association".into(), "test".into(), 1_700_000_000,
    );
    row.source_drawer_id = Some(a.into());
    row.target_drawer_id = Some(b.into());
    row
}

fn assert_ab_proposed(sink: &Sink) {
    assert_eq!(sink.proposals.len(), 1);
    assert_eq!(sink.proposals[0].target, "a");
    assert!(sink.proposals[0].justification.contains("a<->b"));
}

#[test]
fn theta_active_declared_tunnel_suppresses_pair() {
    let _guard = crate::serial::shared();
    let mut reader = Reader { rows: vec![tunnel("a", "b")], ..Reader::default() };
    let mut sink = Sink::default();
    let mut daemon = DreamingDaemon::new(policy());
    let report = daemon.run_theta_cycle(T0, &reader, &mut sink).expect("two used drawers form a pair");

    assert!(sink.proposals.is_empty(), "active declared a-b must not be proposed");
    assert_eq!(report.suppressed_duplicates, 1);
    assert!(!daemon.daemon_state().proposed_keys.contains(&"a|b".to_string()));

    reader.traces = traces("c", "d");
    reader.rows = vec![tunnel("a", "b").with_retired()];
    daemon.run_theta_cycle(T0 + 86_401.0, &reader, &mut sink).expect("c-d forms a pair");
    assert_eq!(sink.proposals.len(), 1);
    assert_eq!(sink.proposals[0].target, "c");
    assert!(sink.proposals[0].justification.contains("c<->d"));
    assert!(!sink.proposals.iter().any(|proposal| proposal.justification.contains("a<->b")));
    assert!(!daemon.daemon_state().proposed_keys.contains(&"a|b".to_string()));

    reader.traces = traces("a", "b");
    daemon.run_theta_cycle(T0 + 172_802.0, &reader, &mut sink).expect("a-b forms a pair again");
    assert_eq!(sink.proposals.len(), 2);
    assert!(sink.proposals[1].justification.contains("a<->b"));
}

#[test]
fn theta_retired_declared_tunnel_does_not_suppress_pair() {
    let _guard = crate::serial::shared();
    let reader = Reader { rows: vec![tunnel("a", "b").with_retired()], ..Reader::default() };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_theta_cycle(T0, &reader, &mut sink)
        .expect("two used drawers form a pair");

    assert_ab_proposed(&sink);
    assert_eq!(report.suppressed_duplicates, 0);
}

#[test]
fn theta_tombstoned_declared_tunnel_does_not_suppress_pair() {
    let _guard = crate::serial::shared();
    let mut row = tunnel("a", "b");
    row.tombstoned_at = Some(1_700_000_000);
    let reader = Reader { rows: vec![row], ..Reader::default() };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_theta_cycle(T0, &reader, &mut sink)
        .expect("two used drawers form a pair");

    assert_ab_proposed(&sink);
    assert_eq!(report.suppressed_duplicates, 0);
}

#[test]
fn theta_active_dreamed_tunnel_suppresses_pair() {
    let _guard = crate::serial::shared();
    let reader = Reader {
        active: vec![DreamingTunnelItem {
            id: "T1".into(), source_drawer_id: "a".into(), target_drawer_id: "b".into(),
        }],
        ..Reader::default()
    };
    let mut sink = Sink::default();
    let mut daemon = DreamingDaemon::new(policy());
    let report = daemon.run_theta_cycle(T0, &reader, &mut sink).expect("two used drawers form a pair");

    assert!(sink.proposals.is_empty());
    assert_eq!(report.suppressed_duplicates, 1);
    assert!(!daemon.daemon_state().proposed_keys.contains(&"a|b".to_string()));
}

#[test]
fn theta_prior_proposal_suppression_unchanged() {
    let _guard = crate::serial::shared();
    let reader = Reader::default();
    let mut sink = Sink::default();
    let mut daemon = DreamingDaemon::new(policy());
    daemon.run_theta_cycle(T0, &reader, &mut sink).expect("first cycle forms a pair");
    assert_ab_proposed(&sink);

    let report = daemon.run_theta_cycle(T0 + 86_400.0, &reader, &mut sink)
        .expect("second cycle forms a pair");
    assert_ab_proposed(&sink);
    assert_eq!(report.suppressed_duplicates, 1);
}

#[test]
fn theta_non_active_lifecycle_declared_tunnel_does_not_suppress_pair() {
    let _guard = crate::serial::shared();
    let reader = Reader {
        rows: vec![tunnel("a", "b").with_lifecycle(TunnelLifecycle::Proposed)],
        ..Reader::default()
    };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_theta_cycle(T0, &reader, &mut sink)
        .expect("two used drawers form a pair");

    assert_ab_proposed(&sink);
    assert_eq!(report.suppressed_duplicates, 0);
}
