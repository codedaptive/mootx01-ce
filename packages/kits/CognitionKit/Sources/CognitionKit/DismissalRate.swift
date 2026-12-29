import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// One parentNodeId's dismissal rate — withdrawn / (active + withdrawn),
/// the enacted "bias against."
public struct DismissalRate: Sendable, Equatable, Codable {
    public let nodeId: String
    public let rate: Double
    public init(nodeId: String, rate: Double) {
        self.nodeId = nodeId
        self.rate = rate
    }
}
