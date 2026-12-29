use genius_locus_kit::brain::signals::{
    ByReferenceValiditySignal, ConsolidationSignal, ContradictionSweepSignal, DecaySweepSignal,
    EndOfDayTournamentSignal, FactExtractionSignal, MaintenanceSignal, TemporalCausalitySignal,
    TrainingSignal,
};

/// The preference-gated signals. Each is registered while its estate
/// preference is not Off and unregistered when it is, every tick.
pub(super) const MANAGED_PREFERENCE_SIGNAL_NAMES: [&str; 9] = [
    FactExtractionSignal::SIGNAL_NAME,
    ConsolidationSignal::SIGNAL_NAME,
    ContradictionSweepSignal::SIGNAL_NAME,
    MaintenanceSignal::SIGNAL_NAME,
    DecaySweepSignal::SIGNAL_NAME,
    ByReferenceValiditySignal::SIGNAL_NAME,
    TemporalCausalitySignal::SIGNAL_NAME,
    TrainingSignal::SIGNAL_NAME,
    EndOfDayTournamentSignal::SIGNAL_NAME,
];
