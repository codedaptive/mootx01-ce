// codechi:test zit
// ─── Preference-gated signals ────────────────────────────────────────────────
//
// Parity with Swift's preferenceGatedSignalsRegisterOnlyWithLiveCycles: the
// consolidation sweep and the contradiction sweep have no no-op default. They
// are present in the spec set only when the host passes a live cycle (the
// host's non-Off preference path) and absent otherwise (the Off path).

use std::sync::Arc;

use genius_locus_kit::brain::signals::{
    preference_gated_standing_signal_names, ContradictionSweepSignal,
};
use genius_locus_kit::{
    default_standing_signal_names, default_standing_signal_specs, ByReferenceValiditySignal,
    ConsolidationSignal, DecaySweepSignal, EndOfDayTournamentSignal, MaintenanceSignal,
    TemporalCausalitySignal, TrainingSignal,
};

use super::support::make_empty_vector_store;

/// Gate: `None` for all eight preference-gated cycles → none of the eight
/// names in the spec set, and none of them in the always-on roster.
#[test]
fn preference_gated_signals_absent_without_live_cycles() {
    let specs = default_standing_signal_specs(
        make_empty_vector_store(), "test-model", None, None, None, None, None, None, None, None, None, None, None, None, None, None,
    );
    let names: Vec<&str> = specs.iter().map(|s| s.name.as_str()).collect();
    assert!(!names.contains(&ConsolidationSignal::SIGNAL_NAME));
    assert!(!names.contains(&ContradictionSweepSignal::SIGNAL_NAME));
    assert!(!names.contains(&MaintenanceSignal::SIGNAL_NAME));
    assert!(!names.contains(&DecaySweepSignal::SIGNAL_NAME));
    assert!(!names.contains(&ByReferenceValiditySignal::SIGNAL_NAME));
    assert!(!names.contains(&TemporalCausalitySignal::SIGNAL_NAME));
    assert!(!names.contains(&TrainingSignal::SIGNAL_NAME));
    assert!(!names.contains(&EndOfDayTournamentSignal::SIGNAL_NAME));
    for gated in preference_gated_standing_signal_names() {
        assert!(
            !default_standing_signal_names().contains(&gated),
            "{gated} must not sit in the always-on roster"
        );
    }
}

/// Gate: `Some` for all eight preference-gated cycles → all eight names
/// present, and the spec set is exactly the always-on roster plus the eight
/// gated signals. Building a spec never invokes its cycle, so an erroring
/// closure is enough to prove the wiring.
#[test]
fn preference_gated_signals_present_with_live_cycles() {
    let consolidation_cycle: Arc<
        dyn Fn() -> Result<
                genius_locus_kit::brain::consolidation_cycle::ConsolidationSweepReport,
                String,
            > + Send
            + Sync,
    > = Arc::new(|| Err("unfired".into()));
    let contradiction_sweep_cycle: Arc<
        dyn Fn() -> Result<
                genius_locus_kit::brain::conflict_projection_sweep::ConflictTunnelProposalReport,
                String,
            > + Send
            + Sync,
    > = Arc::new(|| Err("unfired".into()));
    let specs = default_standing_signal_specs(
        make_empty_vector_store(),
        "test-model",
        None,
        None,
        None,
        None,
        None,
        None,
        Some(consolidation_cycle),
        Some(contradiction_sweep_cycle),
        Some(Arc::new(|| Err("unfired".into()))),
        Some(Arc::new(|| Err("unfired".into()))),
        Some(Arc::new(|| Err("unfired".into()))),
        Some(Arc::new(|| Err("unfired".into()))),
        Some(Arc::new(|| Err("unfired".into()))),
        Some(Arc::new(|| Err("unfired".into()))),
    );
    let mut names: Vec<String> = specs.iter().map(|s| s.name.clone()).collect();
    assert!(names.iter().any(|n| n == ConsolidationSignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == ContradictionSweepSignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == MaintenanceSignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == DecaySweepSignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == ByReferenceValiditySignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == TemporalCausalitySignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == TrainingSignal::SIGNAL_NAME));
    assert!(names.iter().any(|n| n == EndOfDayTournamentSignal::SIGNAL_NAME));
    names.sort();
    let mut expected: Vec<String> = default_standing_signal_names()
        .iter()
        .chain(preference_gated_standing_signal_names().iter())
        .map(|s| s.to_string())
        .collect();
    expected.sort();
    assert_eq!(names, expected);
}
