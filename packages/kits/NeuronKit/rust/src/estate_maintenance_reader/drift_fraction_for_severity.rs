// estate_maintenance_reader/drift_fraction_for_severity.rs
//
// The `drift_fraction_for_severity` function.

use locus_kit::learned_reference::DriftSeverity;

// ── Drift-severity to fraction mapping ───────────────────────────────

/// Map a `DriftSeverity` axis value to a drift fraction in `[0, 1]`.
///
/// The mapping mirrors what the maintenance spec intends for the
/// `byReferenceDriftThreshold` predicate (default 0.25):
///
/// - `None`     → 0.0  — no drift recorded; below threshold → no proposal
/// - `Minor`    → 0.25 — at the default threshold → proposal emitted
/// - `Major`    → 0.50 — clear drift → proposal emitted
/// - `Critical` → 1.0  — severe drift → proposal emitted
///
/// The fractions are anchored at the default policy threshold (0.25) so
/// `Minor` severity exactly triggers a proposal with the default policy —
/// matching the spec's intent that Minor is actionable.
pub(super) fn drift_fraction_for_severity(severity: DriftSeverity) -> f32 {
    match severity {
        DriftSeverity::None     => 0.0,
        DriftSeverity::Minor    => 0.25,
        DriftSeverity::Major    => 0.50,
        DriftSeverity::Critical => 1.0,
    }
}
