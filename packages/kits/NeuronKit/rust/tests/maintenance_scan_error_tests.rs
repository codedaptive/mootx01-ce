// codechi:test rit
//! A failed `MaintenanceSubstrateReader::scan` is returned unchanged by
//! `run_cycle_scoped`, `run_cycle` and `pump`: no sink write, no daemon-state
//! change, no health duty, and `pump` fires again on the next call. Also pins
//! the node-invariant count: only an empty `parent_node_id` is a violation.

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use genius_locus_kit::VerbDispatchError;
use neuron_kit::maintenance_cycle::{MaintenanceCategories, PerformanceHealthDuty};
use neuron_kit::{
    MaintenanceDaemon, MaintenanceDiaryEntry, MaintenancePolicy, MaintenanceProposalSink,
    MaintenanceProposeFrameOut, MaintenanceScan, MaintenanceSubstrateReader, NodeInvariantRow,
};

struct ErrorReader;

impl MaintenanceSubstrateReader for ErrorReader {
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
        Err(VerbDispatchError::EstateNotOpen { estate_uuid: [7u8; 16] })
    }
}

struct ScanReader(MaintenanceScan);

impl MaintenanceSubstrateReader for ScanReader {
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
struct RecordingSink {
    proposals: usize,
    diaries: Vec<MaintenanceDiaryEntry>,
    enrichment_updates: usize,
}

impl MaintenanceProposalSink for RecordingSink {
    fn propose(&mut self, _frame: MaintenanceProposeFrameOut) -> Result<(), String> {
        self.proposals += 1;
        Ok(())
    }

    fn record_cycle_diary(&mut self, entry: MaintenanceDiaryEntry) {
        self.diaries.push(entry);
    }

    fn update_enrichment_status(&mut self, _row_id: &str, _provenance: i64, _now: f64) {
        self.enrichment_updates += 1;
    }
}

struct CountingDuty(Arc<AtomicUsize>);

impl PerformanceHealthDuty for CountingDuty {
    fn run_health_duty(
        &mut self,
        _watermark_ms: i64,
        _now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    }
}

#[test]
fn run_cycle_scoped_returns_the_scan_error_and_writes_nothing() {
    let mut daemon = MaintenanceDaemon::new(MaintenancePolicy::default());
    let mut initial = daemon.daemon_state();
    initial.cycle_count = 4;
    initial.proposed_keys = vec!["existing".into()];
    initial.last_audit_check_epoch_secs = Some(100.0);
    daemon.restore_state(initial);
    let before = daemon.daemon_state();
    let mut sink = RecordingSink::default();

    let result = daemon.run_cycle_scoped(1_700_000_000.0, &ErrorReader, &mut sink, MaintenanceCategories::ALL);

    assert_eq!(result.unwrap_err(), VerbDispatchError::EstateNotOpen { estate_uuid: [7u8; 16] });
    assert_eq!(sink.proposals, 0);
    assert!(sink.diaries.is_empty());
    assert_eq!(sink.enrichment_updates, 0);
    assert_eq!(daemon.daemon_state(), before);
}

#[test]
fn run_cycle_returns_the_scan_error_and_runs_no_duty() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut daemon = MaintenanceDaemon::new(MaintenancePolicy::default())
        .with_duty(Box::new(CountingDuty(Arc::clone(&calls))));
    let mut sink = RecordingSink::default();

    let result = daemon.run_cycle(1_700_000_000.0, &ErrorReader, &mut sink);

    assert_eq!(result.unwrap_err(), VerbDispatchError::EstateNotOpen { estate_uuid: [7u8; 16] });
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn pump_returns_the_scan_error_and_fires_again_on_the_next_pump() {
    let mut daemon = MaintenanceDaemon::new(MaintenancePolicy::default());
    let mut sink = RecordingSink::default();
    let now = 1_700_000_000.0;

    let result = daemon.pump(now, &ErrorReader, &mut sink);
    assert_eq!(result.unwrap_err(), VerbDispatchError::EstateNotOpen { estate_uuid: [7u8; 16] });
    assert_eq!(daemon.daemon_state().last_fire_epoch_secs, None);
    let retry = daemon.pump(now, &ScanReader(MaintenanceScan::default()), &mut sink);
    assert!(matches!(retry, Ok(Some(_))));
}

#[test]
fn node_invariant_counts_empty_parents_only() {
    let mut daemon = MaintenanceDaemon::new(MaintenancePolicy::default());
    let mut sink = RecordingSink::default();
    let reader = ScanReader(MaintenanceScan {
        node_invariant_rows: vec![
            NodeInvariantRow { drawer_id: "d1".into(), parent_node_id: "P1".into() },
            NodeInvariantRow { drawer_id: "d2".into(), parent_node_id: "P1".into() },
            NodeInvariantRow { drawer_id: "d3".into(), parent_node_id: "".into() },
        ],
        ..MaintenanceScan::default()
    });

    let report = daemon.run_cycle(1_700_000_000.0, &reader, &mut sink).unwrap();

    assert_eq!(report.node_invariant_violations, 1);
    assert!(report.diary_entry.entry.contains("node-invariant-violations 1"));
    assert_eq!(sink.diaries.len(), 1);
    assert!(sink.diaries[0].entry.contains("node-invariant-violations 1"));
}
