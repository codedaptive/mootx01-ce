// ActionOutcomeCell.swift
//
// Part of the action-outcome matrix; the overview is in ActionOutcomeMatrix.swift.

import Foundation
import SubstrateTypes

public struct ActionOutcomeCell: Equatable, Sendable {
    public var successCount: UInt32
    public var totalCount: UInt32
    public var lastUpdateHLC: HLC

    public init(successCount: UInt32 = 0,
                totalCount: UInt32 = 0,
                lastUpdateHLC: HLC) {
        self.successCount = successCount
        self.totalCount = totalCount
        self.lastUpdateHLC = lastUpdateHLC
    }

    /// Empirical success rate. Zero for empty cells.
    @inlinable
    public var successRate: Float32 {
        guard totalCount > 0 else { return 0 }
        return Float32(successCount) / Float32(totalCount)
    }

    /// Wilson lower bound (95% confidence). Provides a more
    /// conservative ranking signal than raw rate for cells with
    /// few observations.
    public var wilsonLowerBound: Float32 {
        guard totalCount > 0 else { return 0 }
        let n = Float32(totalCount)
        let phat = successRate
        let z: Float32 = 1.96
        let denom = 1 + (z * z) / n
        let centre = phat + (z * z) / (2 * n)
        let margin = z * (phat * (1 - phat) / n + (z * z) / (4 * n * n)).squareRoot()
        return (centre - margin) / denom
    }
}
