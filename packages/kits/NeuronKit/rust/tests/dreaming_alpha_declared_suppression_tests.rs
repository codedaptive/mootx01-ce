// codechi:test rit
//! REM-ALPHA declared suppression and retired dreamed-tunnel revival seams.

use std::sync::{Arc, Mutex};

use intellectus_lib::{StatSample, StatsSink};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelLifecycle;
use neuron_kit::dreaming_cycle::{
    DreamTunnelPair, DreamingDaemon, DreamingDiaryEntry, DreamingPolicy,
    DreamingProposalSink, DreamingSubstrateReader, DreamingTunnelItem, ProposeFrameOut,
    RecallTraceItem, RecallTraceRewardSource, TunnelLink,
};

#[derive(Default)]
struct Reader {
    windows: Vec<Vec<String>>,
    existing: Vec<TunnelLink>,
    rows: Vec<Tunnel>,
    active: Vec<DreamingTunnelItem>,
}

impl DreamingSubstrateReader for Reader {
    fn recent_recall_traces(&self) -> Vec<RecallTraceItem> { vec![] }
    fn drain_dreaming_window(&self) -> Vec<Vec<String>> { self.windows.clone() }
    fn existing_tunnels(&self) -> Vec<TunnelLink> { self.existing.clone() }
    fn existing_tunnel_rows(&self) -> Vec<Tunnel> { self.rows.clone() }
    fn dreamed_active_tunnels(&self) -> Vec<DreamingTunnelItem> { self.active.clone() }
}

#[derive(Default)]
struct Sink {
    pairs: Vec<DreamTunnelPair>,
    retired: Vec<String>,
}

impl DreamingProposalSink for Sink {
    fn propose(&mut self, _: ProposeFrameOut) {}
    fn record_cycle_diary(&mut self, _: DreamingDiaryEntry) {}
    fn prune_recall_traces(&mut self, _: &str) {}
    fn write_dreamed_tunnels(&mut self, pairs: &[DreamTunnelPair], _: &str, _: f64) {
        self.pairs.extend_from_slice(pairs);
    }
    fn retire_tunnel(&mut self, id: &str, _: &str, _: i64) {
        self.retired.push(id.to_string());
    }
}

#[derive(Default)]
struct Metrics(Mutex<Vec<StatSample>>);
impl StatsSink for Metrics {
    fn receive(&self, sample: StatSample) { self.0.lock().unwrap().push(sample); }
}

fn policy() -> DreamingPolicy {
    DreamingPolicy { min_success_rate: 0.0, min_confidence: 0.0, min_attempts: 1, ..DreamingPolicy::default() }
}

fn pair(a: &str, b: &str) -> DreamTunnelPair {
    DreamTunnelPair { source_drawer_id: a.into(), target_drawer_id: b.into() }
}

fn link(a: &str, b: &str) -> TunnelLink {
    TunnelLink { source_drawer_id: Some(a.into()), target_drawer_id: Some(b.into()) }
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

fn window(a: &str, b: &str) -> Vec<String> { vec![a.into(), b.into()] }

#[test]
fn alpha_declared_tunnel_suppresses_pair() {
    let metrics = Arc::new(Metrics::default());
    let _guard = crate::serial::capture(Arc::clone(&metrics));
    let reader = Reader {
        windows: vec![window("a", "b"), window("c", "d")],
        rows: vec![tunnel("a", "b")],
        ..Reader::default()
    };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_cycle(
        1_700_000_000.0, "cycle", &reader, &RecallTraceRewardSource, &mut sink,
    );
    assert_eq!(report.dreamed_tunnel_pairs, vec![pair("c", "d")]);
    assert_eq!(sink.pairs, vec![pair("c", "d")]);
    assert_eq!(report.suppressed_duplicates, 1);
    let samples = metrics.0.lock().unwrap();
    let complete: Vec<_> = samples.iter().filter_map(|sample| match sample {
        StatSample::Metric { name, tags, .. }
            if name == "neuronkit.dream.cycle" && tags.get("status").map(String::as_str) == Some("complete") => Some(tags),
        _ => None,
    }).collect();
    assert_eq!(complete.len(), 1);
    assert_eq!(complete[0].get("dreamed_tunnels").map(String::as_str), Some("1"));
}

#[test]
fn alpha_retired_declared_tunnel_suppresses_pair() {
    let _guard = crate::serial::shared();
    for row in [
        tunnel("a", "b").with_retired(),
        tunnel("a", "b").with_retired().with_lifecycle(TunnelLifecycle::Proposed),
    ] {
        let reader = Reader {
            windows: vec![window("a", "b"), window("c", "d")],
            rows: vec![row],
            ..Reader::default()
        };
        let mut sink = Sink::default();
        let report = DreamingDaemon::new(policy()).run_cycle(
            1_700_000_000.0, "cycle", &reader, &RecallTraceRewardSource, &mut sink,
        );
        assert_eq!(report.dreamed_tunnel_pairs, vec![pair("c", "d")]);
        assert_eq!(sink.pairs, vec![pair("c", "d")]);
        assert_eq!(report.suppressed_duplicates, 1);
    }
}

#[test]
fn alpha_tombstoned_declared_tunnel_does_not_suppress_pair() {
    let _guard = crate::serial::shared();
    let mut row = tunnel("a", "b");
    row.tombstoned_at = Some(1_700_000_000);
    let reader = Reader {
        windows: vec![window("a", "b")],
        rows: vec![row],
        ..Reader::default()
    };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_cycle(
        1_700_000_000.0, "cycle", &reader, &RecallTraceRewardSource, &mut sink,
    );
    assert_eq!(report.dreamed_tunnel_pairs, vec![pair("a", "b")]);
    assert_eq!(sink.pairs, vec![pair("a", "b")]);
    assert_eq!(report.suppressed_duplicates, 0);
}

#[test]
fn alpha_retired_dreamed_tunnel_does_not_suppress_pair() {
    let _guard = crate::serial::shared();
    let reader = Reader {
        windows: vec![window("a", "b")],
        existing: vec![link("a", "b")],
        rows: vec![tunnel("a", "b").with_dreamed_provenance().with_retired()],
        ..Reader::default()
    };
    let mut sink = Sink::default();
    let report = DreamingDaemon::new(policy()).run_cycle(
        1_700_000_000.0, "cycle", &reader, &RecallTraceRewardSource, &mut sink,
    );
    assert_eq!(report.dreamed_tunnel_pairs, vec![pair("a", "b")]);
    assert_eq!(sink.pairs, vec![pair("a", "b")]);
    assert_eq!(report.suppressed_duplicates, 0);
}

#[test]
fn omega_retired_dreamed_tunnel_pair_is_resent_by_later_gated_co_recall() {
    let _guard = crate::serial::shared();
    let mut reader = Reader {
        existing: vec![link("a", "b")],
        rows: vec![tunnel("a", "b").with_dreamed_provenance()],
        active: vec![DreamingTunnelItem {
            id: "T1".into(), source_drawer_id: "a".into(), target_drawer_id: "b".into(),
        }],
        ..Reader::default()
    };
    let mut daemon = DreamingDaemon::new(policy());
    let mut sink = Sink::default();
    daemon.run_omega_cycle(1_700_000_000.0, &reader, &mut sink).expect("OMEGA evaluates tunnel");
    assert_eq!(sink.retired, vec!["T1"]);
    reader.active.clear();
    reader.rows[0] = reader.rows[0].with_retired();
    reader.windows = vec![window("a", "b")];
    let report = daemon.run_cycle(
        1_700_000_001.0, "later", &reader, &RecallTraceRewardSource, &mut sink,
    );
    assert_eq!(report.dreamed_tunnel_pairs, vec![pair("a", "b")]);
    assert_eq!(sink.pairs, vec![pair("a", "b")]);
}
