import Foundation
import LocusKit
import SynapseKit

public extension GeniusLocusKit {

    /// Names of the six always-on standing signals, in the order they
    /// are registered by `registerDefaultStandingSignals`. Exposed as a
    /// stable array so tests and diagnostics can assert against the
    /// vocabulary without hard-coding string literals. The eight
    /// preference-gated signals are listed separately in
    /// `preferenceGatedStandingSignalNames` so this count stays exact for
    /// an estate that has opted out of any of them.
    static var defaultStandingSignalNames: [String] {
        [
            DreamingSignal.signalName,
            VectorSimilaritySignal.signalName,
            ContradictionScoutSignal.signalName,
            AnomalySweepSignal.signalName,
            SpanEncodeSignal.signalName,
            FactExtractionSignal.signalName,
        ]
    }

    /// Names of the eight preference-gated standing signals that
    /// `registerDefaultStandingSignals` registers only when handed a live
    /// cycle closure: the consolidation sweep (estate preference
    /// `.consolidation`), the contradiction sweep (`.contradictionSweep`),
    /// the maintenance family — maintenance-daemon, decay-sweep and
    /// by-reference-validity — which share the `.maintenance` preference
    /// and each drive one category of the NeuronKit maintenance engine,
    /// and the adaptive-recall trio — temporal-causality-fold,
    /// training-daemon and end-of-day-tournament — which share the
    /// `.adaptiveRecall` preference: the first two keep the matrix tier
    /// learning from the audit log, the third folds the day's recall traces
    /// into `recall_ratings`.
    static var preferenceGatedStandingSignalNames: [String] {
        [
            ConsolidationSignal.signalName,
            ContradictionSweepSignal.signalName,
            MaintenanceSignal.signalName,
            DecaySweepSignal.signalName,
            ByReferenceValiditySignal.signalName,
            TemporalCausalitySignal.signalName,
            TrainingSignal.signalName,
            EndOfDayTournamentSignal.signalName,
        ]
    }
}
