// codechi:test rit
// Signals that run an injected cycle and report its counts: maintenance,
// decay sweep, by-reference validity, the end-of-day tournament and training.

use std::sync::Arc;

use genius_locus_kit::brain::end_of_day_tournament::TournamentReport;
use genius_locus_kit::{
    ByReferenceValiditySignal, DecaySweepSignal, EndOfDayTournamentSignal, MaintenanceSignal,
    TrainingSignal,
};

use super::support::{fire, first_fire_nanos, make_scheduler, T0_NANOS};

#[test]
fn maintenance_signal_runs_injected_cycle_and_reports_tombstone_count() {
    let cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> = Arc::new(|| Ok(2));
    let report = fire(MaintenanceSignal::spec(Arc::new(move || cycle())));
    assert_eq!(report.name, "maintenance-daemon");
    assert_eq!(report.emission_count, 1, "one diagnostic per fire; proposals come from the engine's sink");
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "maintenance-daemon.complete");
    assert!(report.recent_diagnostics[0].detail.contains("2 tombstone candidate(s)"));
}

#[test]
fn decay_sweep_signal_runs_injected_cycle_and_reports_decay_count() {
    let cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> = Arc::new(|| Ok(3));
    let report = fire(DecaySweepSignal::spec(Arc::new(move || cycle())));
    assert_eq!(report.name, "decay-sweep");
    assert_eq!(report.emission_count, 1, "one diagnostic per fire; proposals come from the engine's sink");
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "decay-sweep.complete");
    assert!(report.recent_diagnostics[0].detail.contains("3 decay candidate(s)"));
}

#[test]
fn by_reference_validity_signal_runs_injected_cycle_and_reports_drift_count() {
    let cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> = Arc::new(|| Ok(1));
    let report = fire(ByReferenceValiditySignal::spec(Arc::new(move || cycle())));
    assert_eq!(report.name, "by-reference-validity");
    assert_eq!(report.emission_count, 1, "one diagnostic per fire; proposals come from the engine's sink");
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "by-reference-validity.complete");
    assert!(report.recent_diagnostics[0].detail.contains("1 drift(s)"));
}

#[test]
fn end_of_day_tournament_signal_runs_injected_cycle_and_reports_counts() {
    let cycle: Arc<dyn Fn() -> Result<TournamentReport, String> + Send + Sync> =
        Arc::new(|| Ok(TournamentReport { contests: 2, rated_drawers: 3 }));
    let report = fire(EndOfDayTournamentSignal::spec(Arc::new(move || cycle())));
    assert_eq!(report.name, "end-of-day-tournament");
    assert_eq!(report.emission_count, 1, "one diagnostic per fire; ratings are written by the cycle");
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "end-of-day-tournament.complete");
    assert!(report.recent_diagnostics[0].detail.contains("contests=2 ratedDrawers=3"));
}

// ─── brain-layer governor ownership: TrainingSignal parity tests ─────────────────────────────────

/// Parity with Swift's `trainingSignalFiresTrainingDaemonRunOnce`.
/// The training signal's live spec must invoke `TrainingDaemon::run_once`
/// on each fire and emit exactly one diagnostic per tick regardless of
/// the gate state (dormant or active).
#[test]
fn training_signal_fires_training_daemon_run_once() {
    use genius_locus_kit::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
    use genius_locus_kit::matrix::{MatrixCalibrationRegistry, MatrixTier};
    use genius_locus_kit::training::{TrainingDaemon, TrainingThresholdGate};
    use std::sync::Mutex;
    use substrate_types::hlc::HLC;

    // Build a 12-entry capture log so the pipeline has work to do.
    let mut log = UnifiedAuditLog::new();
    for i in 0usize..12 {
        let mut bytes = [0u8; 16];
        bytes[0] = (i & 0xFF) as u8;
        log.add(UnifiedAuditEntry::new(
            AuditTier::Locus,
            HLC::new(1_000 + i as i64, 0, 1),
            UnifiedAuditVerb::Capture,
            EntryUUID(bytes),
            "tag_bits".to_string(),
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Bitmap(1u64 << (i % 8)),
            None,
        ));
    }

    // Shared mutable state wrapped in Mutex for the Fn closure.
    // Zero threshold so the gate is always open and the pipeline runs.
    let daemon = Arc::new(Mutex::new(
        TrainingDaemon::new(TrainingThresholdGate::new(0))
    ));
    let tier = Arc::new(Mutex::new(MatrixTier::new()));
    let calibration = Arc::new(Mutex::new(MatrixCalibrationRegistry::default()));
    let audit_log = Arc::new(log);

    let daemon_c = daemon.clone();
    let tier_c = tier.clone();
    let calibration_c = calibration.clone();
    let log_c = audit_log.clone();

    let spec = TrainingSignal::spec(Arc::new(move || {
        let mut d = daemon_c.lock().unwrap();
        let mut t = tier_c.lock().unwrap();
        let mut cal = calibration_c.lock().unwrap();
        let tick = d.run_once(&log_c, &mut t, &mut cal);
        Ok(format!(
            "active={} transitions={} considered={}",
            tick.decision.is_active(),
            tick.decision.transition_count(),
            tick.pass_result.transitions_considered
        ))
    }));

    let cadence = TrainingSignal::DEFAULT_CADENCE_SECONDS;
    let mut scheduler = make_scheduler();
    let id = scheduler.register(spec, T0_NANOS);
    scheduler.tick(first_fire_nanos(cadence)).expect("tick");

    let report = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("training-daemon signal must appear in the report");

    assert_eq!(report.name, "training-daemon");
    assert_eq!(
        report.emission_count, 1,
        "training signal emits one diagnostic per tick regardless of gate state"
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "training-daemon.tick",
        "live spec must emit training-daemon.tick title on every fire"
    );

    // Gate was zero-threshold → pipeline ran. Primary correctness assertion:
    // run_once was invoked, not no-op'd.
    let live_row_count = tier.lock().unwrap().live_row_count;
    assert_eq!(
        live_row_count, 12,
        "training daemon must enrich when gate is open (threshold=0, 12 captures)"
    );
}
