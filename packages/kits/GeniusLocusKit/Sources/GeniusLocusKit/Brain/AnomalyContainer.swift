import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

/// One unit of the anomaly sweep: a container (a chest, or a room holding
/// drawers directly) and the room it belongs to.
public struct AnomalyContainer: Sendable, Equatable, Hashable {
    /// The container node id, the drawers' `parentNodeId`.
    public let nodeId: String
    public let wing: String
    public let room: String
    public init(nodeId: String, wing: String, room: String) {
        self.nodeId = nodeId; self.wing = wing; self.room = room
    }
}
