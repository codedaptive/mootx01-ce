// codechi:test zit
// ─── Signal 11: ConsolidationSignal parity tests ──────────────────────────────

use genius_locus_kit::ConsolidationSignal;

use super::support::fire;

/// Parity with Swift `ConsolidationSignal.spec` live path: successful sweep
/// surfaces new_vague_items, fold_ins, and fold_in_rejections counts in the
/// "consolidation-sweep.complete" diagnostic title.
#[test]
fn consolidation_signal_live_spec_emits_complete_diagnostic_on_ok() {
    use genius_locus_kit::brain::consolidation_cycle::ConsolidationSweepReport;
    use std::sync::Arc;

    let spec = ConsolidationSignal::spec(Arc::new(|| {
        Ok(ConsolidationSweepReport {
            new_vague_items: 3,
            fold_ins: 1,
            fold_in_rejections: 0,
            repaired_items: 0,
        })
    }));
    let report = fire(spec);
    assert_eq!(report.name, "consolidation-sweep");
    assert_eq!(
        report.emission_count, 1,
        "live spec emits one diagnostic per tick"
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "consolidation-sweep.complete",
        "live spec emits consolidation-sweep.complete on success"
    );
    // The detail string must surface the report counts so the D10 drift
    // policy can be evaluated from recentDiagnostics (mirrors Swift spec).
    let detail = &report.recent_diagnostics[0].detail;
    assert!(detail.contains("new=3"), "detail must include new_vague_items count");
    assert!(detail.contains("foldIns=1"), "detail must include fold_ins count");
    assert!(
        detail.contains("foldInRejections=0"),
        "detail must include fold_in_rejections count"
    );
    assert!(
        detail.contains("repaired=0"),
        "detail must include repaired_items count (§D.6 #4 repair prologue)"
    );
}

/// Live spec with Err(msg) emits "consolidation-sweep.error" diagnostic —
/// the scheduler's drain loop is not interrupted.
#[test]
fn consolidation_signal_live_spec_emits_error_diagnostic_on_err() {
    use std::sync::Arc;

    let spec = ConsolidationSignal::spec(Arc::new(|| {
        Err("estate unavailable during maintenance window".to_string())
    }));
    let report = fire(spec);
    assert_eq!(report.name, "consolidation-sweep");
    assert_eq!(report.emission_count, 1);
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(
        report.recent_diagnostics[0].title, "consolidation-sweep.error",
        "error path must emit consolidation-sweep.error title"
    );
    assert!(
        report.recent_diagnostics[0]
            .detail
            .contains("estate unavailable"),
        "error detail must propagate the closure's message"
    );
}
