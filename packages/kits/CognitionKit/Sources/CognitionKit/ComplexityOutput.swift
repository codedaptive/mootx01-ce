import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Complexity recipe output: Shannon entropy (and optional mutual information)
/// over the distribution of one or two label fields in the recalled set, plus
/// the total drawer count.
public struct ComplexityOutput: Sendable, Equatable {
    /// Entropy and mutual-information result from the Complexity lens.
    public let result: ComplexityResult
    /// Total drawers in the recalled set.
    public let totalCount: Int

    public init(result: ComplexityResult, totalCount: Int) {
        self.result = result
        self.totalCount = totalCount
    }
}
