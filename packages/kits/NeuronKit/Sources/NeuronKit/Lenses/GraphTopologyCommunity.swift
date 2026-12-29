// GraphTopologyCommunity.swift
//
// One community of the `GraphTopology` that `NeuronKit.graphTopology` (TopologyAnalysis.swift) returns.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

/// One detected Louvain community summarised for constellation labelling.
public struct GraphTopologyCommunity: Sendable, Equatable, Codable {
    /// The Louvain community label — matches member nodes' `communityId`.
    public let id: Int
    /// Number of live drawers assigned to this community.
    public let size: Int
    /// Most frequent classified `udcCode` among the community's member drawers.
    /// Frequency ties break lexicographically ascending for determinism;
    /// "" when every member drawer has an empty or "000" code.
    public let dominantUdcCode: String

    public init(id: Int, size: Int, dominantUdcCode: String) {
        self.id = id; self.size = size; self.dominantUdcCode = dominantUdcCode
    }
}
