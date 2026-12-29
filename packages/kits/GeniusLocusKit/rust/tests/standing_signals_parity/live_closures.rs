// codechi:test zit
// ─── Live-closure injection parity tests ─────────────────────────────────────
//
// These tests run under --features test-seams to confirm that injecting live
// hunt and anomaly closures into default_standing_signal_specs produces
// the "complete" diagnostic titles (not the no-op "fired" titles). This is the
// cross-port parity gate: the Rust resident must reach the same diagnostic
// vocabulary as the Swift resident, where huntCycle and anomalyCycle are wired
// to real EstateCoordinator methods.
//
// The closures here are synthetic (atomic-counter sentinels returning Ok(0)/
// Ok((0,0))) — they verify the spec selection path, not the coordinator
// logic. The coordinator integration is covered by the coordinator tests
// (hunt_contradictions, anomaly_flag_sweep in coordinator/).
// Past 150 lines: its four live-closure tests are one parity gate, 22 to 51 lines each, moved
// whole.

use std::sync::Arc;

use genius_locus_kit::brain::signals::{
    AnomalySweepSignal, ContradictionScoutSignal, FactExtractionSignal, SpanEncodeSignal,
};
use genius_locus_kit::default_standing_signal_specs;

use super::support::{fire, make_empty_vector_store};

/// Parity gate: injecting a live hunt closure selects ContradictionScoutSignal::spec
/// instead of default_spec, so the diagnostic title is
/// "contradiction-scout.pass.complete" (live) not "contradiction-scout.fired" (no-op).
/// Golden pin matches Swift's ContradictionScoutSignal.spec live-path test.
#[test]
fn live_hunt_closure_emits_complete_diagnostic_not_noop_fired() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let hunt_called = Arc::new(AtomicBool::new(false));
    let hunt_called_c = hunt_called.clone();

    // Live hunt cycle: returns (0 proposed, 0 borderline) — empty estate.
    // The closure being called (not default_spec) is what this test gates.
    let hunt_cycle: Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync> =
        Arc::new(move || {
            hunt_called_c.store(true, Ordering::SeqCst);
            Ok((0, 0))
        });

    let store = make_empty_vector_store();
    let specs = default_standing_signal_specs(
        store, "test-model", None, None, Some(hunt_cycle), None, None, None, None, None, None, None, None, None, None, None,
    );

    let scout_spec = specs
        .into_iter()
        .find(|s| s.name == ContradictionScoutSignal::SIGNAL_NAME)
        .expect("contradiction-scout must be in the default spec set");
    let report = fire(scout_spec);

    // The live closure was used — not the no-op default_spec.
    assert!(
        hunt_called.load(Ordering::SeqCst),
        "live hunt closure must be called when Some(hunt_cycle) is injected"
    );
    assert_eq!(report.name, "contradiction-scout");
    assert_eq!(report.emission_count, 1, "live spec emits one diagnostic per tick");
    assert_eq!(report.recent_diagnostics.len(), 1);
    // Golden pin (cross-port): Swift's live huntCycle produces
    // "contradiction-scout.pass.complete"; Rust must match.
    assert_eq!(
        report.recent_diagnostics[0].title,
        "contradiction-scout.pass.complete",
        "live hunt closure must emit .pass.complete, not .fired (no-op title)"
    );
    // Golden pin: detail format matches Swift — "proposed 0 contradiction(s), 0 borderline"
    let detail = &report.recent_diagnostics[0].detail;
    assert!(
        detail.contains("proposed 0 contradiction(s)"),
        "detail must contain proposed count; got: {detail}"
    );
    assert!(
        detail.contains("0 borderline candidate(s)"),
        "detail must contain borderline count; got: {detail}"
    );
}

/// Parity gate: injecting a live anomaly closure selects AnomalySweepSignal::spec
/// instead of default_spec, so the diagnostic title is
/// "anomaly-flag-sweep.complete" (live) not "anomaly-flag-sweep.fired" (no-op).
/// Golden pin matches Swift's AnomalySweepSignal.spec live-path test and the
/// ResidentDaemon anomalyCycle wiring.
#[test]
fn live_anomaly_closure_emits_complete_diagnostic_not_noop_fired() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let anomaly_called = Arc::new(AtomicBool::new(false));
    let anomaly_called_c = anomaly_called.clone();

    // Live anomaly cycle: returns 0 changed drawers — empty estate.
    // The closure being called (not default_spec) is what this test gates.
    let anomaly_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> =
        Arc::new(move || {
            anomaly_called_c.store(true, Ordering::SeqCst);
            Ok(0)
        });

    let store = make_empty_vector_store();
    let specs = default_standing_signal_specs(
        store, "test-model", None, None, None, Some(anomaly_cycle), None, None, None, None, None, None, None, None, None, None,
    );

    let anomaly_spec = specs
        .into_iter()
        .find(|s| s.name == AnomalySweepSignal::SIGNAL_NAME)
        .expect("anomaly-flag-sweep must be in the default spec set");
    let report = fire(anomaly_spec);

    // The live closure was used — not the no-op default_spec.
    assert!(
        anomaly_called.load(Ordering::SeqCst),
        "live anomaly closure must be called when Some(anomaly_cycle) is injected"
    );
    assert_eq!(report.name, "anomaly-flag-sweep");
    assert_eq!(report.emission_count, 1, "live spec emits one diagnostic per tick");
    assert_eq!(report.recent_diagnostics.len(), 1);
    // Golden pin (cross-port): Swift's live anomalyCycle produces
    // "anomaly-flag-sweep.complete"; Rust must match.
    assert_eq!(
        report.recent_diagnostics[0].title,
        "anomaly-flag-sweep.complete",
        "live anomaly closure must emit .complete, not .fired (no-op title)"
    );
    // Golden pin: detail format "updated N drawer(s)" matches the Swift spec
    // factory's format string and the ResidentDaemon diagnostic surface.
    let detail = &report.recent_diagnostics[0].detail;
    assert!(
        detail.contains("updated 0 drawer(s)"),
        "detail must contain changed-drawer count; got: {detail}"
    );
}

/// Parity gate: injecting a live span-encode closure selects SpanEncodeSignal::spec
/// instead of default_spec, so the diagnostic title is
/// "span-encode.complete" (live) not "span-encode.fired" (no-op).
/// Golden pin matches the SpanEncodeSignal.spec live-path title.
#[test]
fn live_span_encode_closure_emits_complete_diagnostic_not_noop_fired() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let span_encode_called = Arc::new(AtomicBool::new(false));
    let span_encode_called_c = span_encode_called.clone();

    // Live span-encode cycle: returns 0 encoded drawers — no pending work.
    // The closure being called (not default_spec) is what this test gates.
    let span_encode_cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> =
        Arc::new(move || {
            span_encode_called_c.store(true, Ordering::SeqCst);
            Ok(0)
        });

    let store = make_empty_vector_store();
    let specs = default_standing_signal_specs(
        store, "test-model", None, None, None, None, Some(span_encode_cycle), None, None, None, None, None, None, None, None, None,
    );

    let span_encode_spec = specs
        .into_iter()
        .find(|s| s.name == SpanEncodeSignal::SIGNAL_NAME)
        .expect("span-encode must be in the default spec set");
    let report = fire(span_encode_spec);

    // The live closure was used — not the no-op default_spec.
    assert!(
        span_encode_called.load(Ordering::SeqCst),
        "live span-encode closure must be called when Some(span_encode_cycle) is injected"
    );
    assert_eq!(report.name, "span-encode");
    assert_eq!(report.emission_count, 1, "live spec emits one diagnostic per tick");
    assert_eq!(report.recent_diagnostics.len(), 1);
    // Golden pin (cross-port): Swift's live spanEncodeCycle produces
    // "span-encode.complete"; Rust must match.
    assert_eq!(
        report.recent_diagnostics[0].title,
        "span-encode.complete",
        "live span-encode closure must emit .complete, not .fired (no-op title)"
    );
    // Golden pin: detail format "encoded N drawer(s)" matches the Swift spec
    // factory's format string.
    let detail = &report.recent_diagnostics[0].detail;
    assert!(
        detail.contains("encoded 0 drawer(s)"),
        "detail must contain encoded-drawer count; got: {detail}"
    );
}

#[test]
fn live_fact_extraction_closure_emits_complete_diagnostic() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let called = Arc::new(AtomicBool::new(false));
    let called_by_cycle = called.clone();
    let cycle: Arc<dyn Fn() -> Result<i64, String> + Send + Sync> = Arc::new(move || {
        called_by_cycle.store(true, Ordering::SeqCst);
        Ok(3)
    });
    let specs = default_standing_signal_specs(
        make_empty_vector_store(), "test-model", None, None, None, None, None, Some(cycle), None, None, None, None, None, None, None, None,
    );
    let report = fire(
        specs
            .into_iter()
            .find(|spec| spec.name == FactExtractionSignal::SIGNAL_NAME)
            .expect("fact-extraction must be in the default spec set"),
    );
    assert!(called.load(Ordering::SeqCst));
    assert_eq!(report.recent_diagnostics[0].title, "fact-extraction.complete");
    assert!(report.recent_diagnostics[0].detail.contains("completed 3 source(s)"));
}
