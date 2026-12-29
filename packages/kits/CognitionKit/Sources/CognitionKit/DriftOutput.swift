import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Drift between the two time windows, with each window's size.
public struct DriftOutput: Sendable, Equatable {
    public let drift: DriftScore
    public let beforeCount: Int
    public let afterCount: Int
    public init(drift: DriftScore, beforeCount: Int, afterCount: Int) {
        self.drift = drift
        self.beforeCount = beforeCount
        self.afterCount = afterCount
    }
}
