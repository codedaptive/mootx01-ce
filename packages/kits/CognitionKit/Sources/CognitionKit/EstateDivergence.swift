import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// How two estates' mental models compare. Low `divergence` =
/// convergent.
public struct EstateDivergence: Sendable, Equatable {
    public let divergence: DriftScore
    public let aCount: Int
    public let bCount: Int
    public init(divergence: DriftScore, aCount: Int, bCount: Int) {
        self.divergence = divergence
        self.aCount = aCount
        self.bCount = bCount
    }
}
