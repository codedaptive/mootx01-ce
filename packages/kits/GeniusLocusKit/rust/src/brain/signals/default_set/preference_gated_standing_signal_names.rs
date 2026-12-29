// brain/signals/default_set/preference_gated_standing_signal_names.rs — the
// names of the eight preference-gated standing signals.

use crate::brain::signals::{
    ByReferenceValiditySignal, ConsolidationSignal, ContradictionSweepSignal, DecaySweepSignal,
    EndOfDayTournamentSignal, MaintenanceSignal, TemporalCausalitySignal, TrainingSignal,
};

/// Stable names of the eight preference-gated standing signals that
/// `default_standing_signal_specs` includes only when handed a live cycle
/// closure: the consolidation sweep (estate preference `consolidation`),
/// the contradiction sweep (`contradiction_sweep`), the maintenance
/// family — maintenance-daemon, decay-sweep, by-reference-validity — which
/// share the `maintenance` preference, and the adaptive-recall trio —
/// temporal-causality-fold, training-daemon, end-of-day-tournament — which
/// share the `adaptive_recall` preference.
pub fn preference_gated_standing_signal_names() -> [&'static str; 8] {
    [
        ConsolidationSignal::SIGNAL_NAME,
        ContradictionSweepSignal::SIGNAL_NAME,
        MaintenanceSignal::SIGNAL_NAME,
        DecaySweepSignal::SIGNAL_NAME,
        ByReferenceValiditySignal::SIGNAL_NAME,
        TemporalCausalitySignal::SIGNAL_NAME,
        TrainingSignal::SIGNAL_NAME,
        EndOfDayTournamentSignal::SIGNAL_NAME,
    ]
}
