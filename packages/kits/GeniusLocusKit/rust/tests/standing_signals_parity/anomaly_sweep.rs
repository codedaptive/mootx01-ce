// codechi:test zit
// ─── Signal 12: AnomalySweepSignal parity tests (P3a) ────────────────────────

use std::sync::Arc;

use genius_locus_kit::brain::signals::AnomalySweepSignal;

use super::support::{fire, first_fire_nanos, make_scheduler, T0_NANOS};

/// Parity with Swift's `AnomalySweepSignal.defaultSpec()` no-op emission.
/// The no-op spec fires an "anomaly-flag-sweep.fired" diagnostic on each tick.
#[test]
fn anomaly_sweep_signal_default_spec_emits_fired_diagnostic() {
    let spec = AnomalySweepSignal::default_spec();
    let report = fire(spec);
    assert_eq!(report.name, "anomaly-flag-sweep");
    assert_eq!(
        report.emission_count, 1,
        "default spec emits one diagnostic per tick"
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "anomaly-flag-sweep.fired",
        "no-op spec must emit anomaly-flag-sweep.fired title"
    );
}

/// Parity with Swift `AnomalySweepSignal.spec` live path: successful sweep
/// surfaces the changed-drawer count in the "anomaly-flag-sweep.complete"
/// diagnostic title. Golden pin: Ok(1) → detail contains "updated 1 drawer(s)".
#[test]
fn anomaly_sweep_signal_live_spec_emits_complete_diagnostic_on_ok() {
    // Golden pin: same closure shape as the Swift spec test. The live sweep
    // returns 1 (one drawer's bit 26 changed). Cross-port golden pin:
    // Swift AnomalyFlagSweepTests uses the same 1-changed count on first run.
    let spec = AnomalySweepSignal::spec(Arc::new(|| Ok(1)));
    let report = fire(spec);
    assert_eq!(report.name, "anomaly-flag-sweep");
    assert_eq!(
        report.emission_count, 1,
        "live spec emits one diagnostic per tick"
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "anomaly-flag-sweep.complete",
        "live spec emits anomaly-flag-sweep.complete on success"
    );
    // The detail string must surface the changed-drawer count so
    // application monitoring can observe sweep activity.
    let detail = &report.recent_diagnostics[0].detail;
    assert!(
        detail.contains("updated 1 drawer(s)"),
        "detail must include changed-drawer count; got: {detail}"
    );
}

/// Parity with Swift error path: Err(msg) emits "anomaly-flag-sweep.error"
/// diagnostic — the scheduler's drain loop is not interrupted.
#[test]
fn anomaly_sweep_signal_live_spec_emits_error_diagnostic_on_err() {
    let spec = AnomalySweepSignal::spec(Arc::new(|| {
        Err("estate handle not available for anomaly sweep".to_string())
    }));
    let report = fire(spec);
    assert_eq!(report.name, "anomaly-flag-sweep");
    assert_eq!(report.emission_count, 1);
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "anomaly-flag-sweep.error",
        "error path must emit anomaly-flag-sweep.error title"
    );
    assert!(
        report.recent_diagnostics[0]
            .detail
            .contains("estate handle not available"),
        "error detail must propagate the closure's message"
    );
}

/// Idempotence golden pin: second sweep call on unchanged estate returns
/// Ok(0). Mirrors Swift `specWithClosureReturningZeroEmitsCompleteWithZeroCount`.
#[test]
fn anomaly_sweep_signal_idempotence_ok_zero_on_second_run() {
    use std::sync::atomic::{AtomicU32, Ordering};
    // First call returns 1 (bit changed), second returns 0 (no change).
    let call_count = Arc::new(AtomicU32::new(0));
    let call_count_c = call_count.clone();
    let spec = AnomalySweepSignal::spec(Arc::new(move || {
        let n = call_count_c.fetch_add(1, Ordering::SeqCst);
        if n == 0 {
            Ok(1) // first run: one drawer bit changed
        } else {
            Ok(0) // subsequent runs: idempotent, no change
        }
    }));

    // Fire twice through a single scheduler to simulate two hourly ticks.
    let cadence = AnomalySweepSignal::DEFAULT_CADENCE_SECONDS;
    let mut scheduler = make_scheduler();
    let id = scheduler.register(spec, T0_NANOS);

    // First tick: bit changed → Ok(1).
    scheduler.tick(first_fire_nanos(cadence)).expect("tick");
    let report_1 = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("signal must appear after first tick");
    // recent_diagnostics accumulates across ticks; use last() for the newest entry.
    let diag_1 = report_1
        .recent_diagnostics
        .last()
        .expect("first tick must produce a diagnostic");
    assert_eq!(diag_1.title, "anomaly-flag-sweep.complete");
    assert!(diag_1.detail.contains("updated 1 drawer(s)"));

    // Second tick: idempotent → Ok(0).
    let second_fire = T0_NANOS + (cadence as i64 * 2 + 2) * 1_000_000_000;
    scheduler.tick(second_fire).expect("tick");
    let report_2 = scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("signal must appear after second tick");
    // After two ticks, recent_diagnostics has two entries; last() is the newest.
    let diag_2 = report_2
        .recent_diagnostics
        .last()
        .expect("second tick must produce a diagnostic");
    assert_eq!(diag_2.title, "anomaly-flag-sweep.complete");
    assert!(
        diag_2.detail.contains("updated 0 drawer(s)"),
        "second run must report zero changed drawers (idempotent); got: {}",
        diag_2.detail
    );
}
