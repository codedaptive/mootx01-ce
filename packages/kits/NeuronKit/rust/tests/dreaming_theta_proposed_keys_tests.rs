// codechi:test rit
use locus_kit::tunnel::Tunnel;
use neuron_kit::dreaming_cycle::{
    DreamingDaemon, DreamingDiaryEntry, DreamingPolicy, DreamingProposalSink,
    DreamingSubstrateReader, DreamingTunnelItem, ProposeFrameOut, RecallTraceItem, TunnelLink,
};

const T0: f64 = 1_700_000_000.0;

struct Reader {
    traces: Vec<RecallTraceItem>,
    declared: Vec<Tunnel>,
    dreamed: Vec<DreamingTunnelItem>,
}

impl Default for Reader {
    fn default() -> Self {
        Self {
            traces: vec![
                RecallTraceItem { target: "a".into(), used: true },
                RecallTraceItem { target: "b".into(), used: true },
            ],
            declared: vec![],
            dreamed: vec![],
        }
    }
}

impl DreamingSubstrateReader for Reader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> { self.traces.clone() }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> { vec![] }
    fn existing_tunnels(&self) -> Vec<TunnelLink> { vec![] }
    fn existing_tunnel_rows(&self) -> Vec<Tunnel> { self.declared.clone() }
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> { self.dreamed.clone() }
}

#[derive(Default)]
struct Sink { proposals: Vec<ProposeFrameOut> }

impl DreamingProposalSink for Sink {
    fn propose(&mut self, frame: ProposeFrameOut) { self.proposals.push(frame); }
    fn record_cycle_diary(&mut self, _: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _: &str) {}
}

fn seeded(keys: &[&str]) -> DreamingDaemon {
    let mut daemon = DreamingDaemon::new(DreamingPolicy {
        min_success_rate: 0.0, min_confidence: 0.0, min_attempts: 1,
        ..DreamingPolicy::default()
    });
    let mut state = daemon.daemon_state();
    state.proposed_keys = keys.iter().map(|key| (*key).to_string()).collect();
    daemon.restore_state(state);
    daemon
}

fn dreamed() -> DreamingTunnelItem {
    DreamingTunnelItem { id: "T1".into(), source_drawer_id: "a".into(), target_drawer_id: "b".into() }
}

fn declared() -> Tunnel {
    let mut row = Tunnel::new(
        "T1".into(), "wing".into(), "room".into(), "wing".into(), "room".into(),
        "association".into(), "test".into(), 1_700_000_000,
    );
    row.source_drawer_id = Some("a".into());
    row.target_drawer_id = Some("b".into());
    row
}

#[test]
fn active_tunnel_settles_proposed_key_dreamed() {
    let mut daemon = seeded(&["a|b"]);
    let reader = Reader { dreamed: vec![dreamed()], ..Reader::default() };
    daemon.run_theta_cycle(T0, &reader, &mut Sink::default()).unwrap();
    assert_eq!(daemon.daemon_state().proposed_keys, Vec::<String>::new());
}

#[test]
fn active_tunnel_settles_proposed_key_declared() {
    let mut daemon = seeded(&["a|b"]);
    let reader = Reader { declared: vec![declared()], ..Reader::default() };
    daemon.run_theta_cycle(T0, &reader, &mut Sink::default()).unwrap();
    assert_eq!(daemon.daemon_state().proposed_keys, Vec::<String>::new());
}

#[test]
fn unsuppressed_key_stays() {
    let mut daemon = seeded(&["a|b", "c|d"]);
    let reader = Reader { dreamed: vec![dreamed()], ..Reader::default() };
    daemon.run_theta_cycle(T0, &reader, &mut Sink::default()).unwrap();
    assert_eq!(daemon.daemon_state().proposed_keys, vec!["c|d"]);
}

#[test]
fn pair_reproposed_after_tunnel_gone() {
    let mut daemon = seeded(&["a|b"]);
    let mut reader = Reader { dreamed: vec![dreamed()], ..Reader::default() };
    let mut sink = Sink::default();
    daemon.run_theta_cycle(T0, &reader, &mut sink).unwrap();
    assert!(sink.proposals.is_empty());
    reader.dreamed.clear();
    daemon.run_theta_cycle(T0 + 86_400.0, &reader, &mut sink).unwrap();
    assert_eq!(sink.proposals.len(), 1);
    assert_eq!(sink.proposals[0].target, "a");
    assert!(sink.proposals[0].justification.contains("a<->b"));
}

#[test]
fn settlement_leaves_suppressed_count_unchanged() {
    let mut daemon = seeded(&["a|b"]);
    let reader = Reader { dreamed: vec![dreamed()], ..Reader::default() };
    let report = daemon.run_theta_cycle(T0, &reader, &mut Sink::default()).unwrap();
    assert_eq!(report.suppressed_duplicates, 1);
    assert_eq!(daemon.daemon_state().proposed_keys, Vec::<String>::new());
}

#[test]
fn no_data_does_not_settle_proposed_key() {
    let mut daemon = seeded(&["a|b"]);
    let reader = Reader {
        traces: vec![RecallTraceItem { target: "a".into(), used: true }],
        dreamed: vec![dreamed()],
        ..Reader::default()
    };
    daemon.run_theta_cycle(T0, &reader, &mut Sink::default());
    assert_eq!(daemon.daemon_state().proposed_keys, vec!["a|b"]);
}
