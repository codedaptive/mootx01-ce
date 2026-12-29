// codechi:test rit
//! `neuronkit.perf_health.duty_error` twin (NEURONKIT_SPEC § 12.6.2).
//!
//! Swift `MaintenanceDaemon` reports `neuronkit.perf_health.duty_error` (value
//! 1.0, tag `cycle` = the completed cycle's number, `ts` = the cycle's `now`)
//! when the health duty throws (MaintenanceDaemon.swift:601). The Rust daemon
//! reports the same metric when `PerformanceHealthDuty::run_health_duty`
//! returns an error. The test isolates this metric with `serial::capture()`,
//! restoring the process-global Intellectus singleton on drop.

use crate::serial;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::VerbDispatchError;
use intellectus_lib::{StatSample, StatsSink};
use neuron_kit::maintenance_cycle::PerformanceHealthDuty;
use neuron_kit::{
    MaintenanceDaemon, MaintenanceDiaryEntry, MaintenancePolicy, MaintenanceProposalSink,
    MaintenanceProposeFrameOut as ProposeOut, MaintenanceScan, MaintenanceSubstrateReader,
};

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

/// A reader over an empty estate scan.
struct EmptyReader;
impl MaintenanceSubstrateReader for EmptyReader {
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
        Ok(MaintenanceScan::default())
    }
}

/// A proposal sink that discards everything; the test reads telemetry only.
struct NullSink;
impl MaintenanceProposalSink for NullSink {
    fn propose(&mut self, _frame: ProposeOut) -> Result<(), String> {
        Ok(())
    }
    fn record_cycle_diary(&mut self, _entry: MaintenanceDiaryEntry) {}
    fn update_enrichment_status(&mut self, _row_id: &str, _p: i64, _now: f64) {}
}

/// A duty that always fails.
struct FailingDuty;
impl PerformanceHealthDuty for FailingDuty {
    fn run_health_duty(
        &mut self,
        _watermark_ms: i64,
        _now_epoch_secs: f64,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        Err("store unavailable".into())
    }
}

/// A failing duty makes the daemon report one `duty_error` metric: value 1.0,
/// tag `cycle` = "1" for the first cycle, `ts` = the cycle's `now`.
#[test]
fn failing_duty_reports_duty_error_with_cycle_tag_and_now() {
    let sink = Arc::new(CapturingSink::default());
    let _guard = serial::capture(Arc::clone(&sink));

    let mut daemon =
        MaintenanceDaemon::new(MaintenancePolicy::default()).with_duty(Box::new(FailingDuty));
    let now = 1_700_000_000.5;
    daemon.run_cycle(now, &EmptyReader, &mut NullSink).expect("maintenance cycle");

    let errors: Vec<(f64, HashMap<String, String>, f64)> = sink
        .samples
        .lock()
        .unwrap()
        .iter()
        .filter_map(|s| match s {
            StatSample::Metric { name, value, tags, ts }
                if name == "neuronkit.perf_health.duty_error" =>
            {
                Some((*value, tags.clone(), *ts))
            }
            _ => None,
        })
        .collect();
    drop(_guard);

    assert_eq!(errors.len(), 1, "exactly one duty_error per failed duty call");
    let (value, tags, ts) = &errors[0];
    assert_eq!(*value, 1.0);
    assert_eq!(tags.get("cycle").map(String::as_str), Some("1"));
    assert_eq!(tags.len(), 1);
    assert_eq!(*ts, now);
}
