// VagueRecallResult.swift
//
// The result of `vagueRecall`; the verb's two-hop design note is in
// GeniusLocusKit+vagueRecall.swift.

import Foundation
import LocusKit
import SubstrateML

/// Result of the two-hop vague recall (§4.4).
public struct VagueRecallResult: Sendable {
    /// Hop-1 hits: vague items in lane-proximity order (distance ASC).
    public let vagueHits: [Drawer]
    /// Hop-1 primary candidates excluded by vague recall's default elevated
    /// sensitivity ceiling. Hydrated hop-2 constituents never contribute.
    public let withheldBySensitivity: Int
    /// Hop-2 answer set: hydrated constituents, hit-order grouped, bounded
    /// by K per hit and M total (D12).
    public let constituents: [Drawer]

    public init(
        vagueHits: [Drawer],
        withheldBySensitivity: Int = 0,
        constituents: [Drawer]
    ) {
        self.vagueHits = vagueHits
        self.withheldBySensitivity = withheldBySensitivity
        self.constituents = constituents
    }
}
