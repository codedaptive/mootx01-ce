import Foundation
import GeniusLocusKit
import NeuronKit

/// Rhythm recipe output: the dominant periodic components extracted from the
/// bit activity series, plus the count of time buckets read.
public struct RhythmOutput: Sendable, Equatable {
    /// Dominant periods sorted by relative magnitude descending.
    public let periods: [DominantPeriod]
    /// Count of time buckets in the series read from the estate.
    public let bucketCount: Int

    public init(periods: [DominantPeriod], bucketCount: Int) {
        self.periods = periods
        self.bucketCount = bucketCount
    }
}
