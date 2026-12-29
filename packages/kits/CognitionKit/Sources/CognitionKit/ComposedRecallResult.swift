import Foundation
import GeniusLocusKit
import LocusKit

/// The composed recall's result: the picked units in pick order, each with
/// its members' ids and times, every score column read, its `replacedBy`
/// and its bodies within the budget (`ComposedUnitBody`); the count of
/// member rows the sensitivity ceiling withheld; the requested signals whose
/// column could not be read (no corpus, no span encoder), in request order;
/// and the per-stage counts.
public struct ComposedRecallResult: Sendable, Equatable {
    /// The picked units with their bodies.
    public let units: [ComposedUnitBody]
    /// Member rows withheld by the default sensitivity ceiling at hydration.
    public let withheld: Int
    /// Requested signals whose source is not registered: their column is
    /// absent from every unit.
    public let absentSignals: [ScoreSignal]
    /// Per-stage counts.
    public let trace: ComposedRecallTrace

    /// A result.
    public init(units: [ComposedUnitBody], withheld: Int, absentSignals: [ScoreSignal], trace: ComposedRecallTrace) {
        self.units = units
        self.withheld = withheld
        self.absentSignals = absentSignals
        self.trace = trace
    }
}
