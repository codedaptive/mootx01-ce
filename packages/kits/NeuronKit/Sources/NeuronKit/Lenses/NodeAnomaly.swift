// NodeAnomaly.swift
//
// The node's write-time anomaly verdict from `NodeMotionLens.classify` (NodeMotionLens.swift).

import Foundation
import GeniusLocusKit
import SubstrateTypes

/// A node-layer anomaly verdict, read hot at write time.
public struct NodeAnomaly: Sendable, Equatable {
    public let rowID: UUID
    public let volatility: Double
    /// The node is being rapidly re-edited — recent volatility over threshold.
    public let isChurning: Bool
    /// The node's topic has moved across its history (supersession-of-place).
    public let reanchored: Bool
    public let currentAnchor: UInt64?

    /// Any anomaly worth surfacing at write time.
    public var isAnomalous: Bool { isChurning || reanchored }

    public init(
        rowID: UUID,
        volatility: Double,
        isChurning: Bool,
        reanchored: Bool,
        currentAnchor: UInt64?
    ) {
        self.rowID = rowID
        self.volatility = volatility
        self.isChurning = isChurning
        self.reanchored = reanchored
        self.currentAnchor = currentAnchor
    }
}
