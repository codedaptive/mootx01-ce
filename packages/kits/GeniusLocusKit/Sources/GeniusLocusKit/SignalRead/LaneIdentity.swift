import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

/// The identity of a lane checkpoint row in any format this kit has written:
/// enough to key it. A row this build cannot decode as a `LaneCentroidCheckpoint`
/// (an older format) is still found, overwritten, and the estate owed a rebuild.
internal struct LaneIdentity: Decodable {
    struct Accumulator: Decodable {
        enum CodingKeys: String, CodingKey { case spaceID = "spaceId" }
        let spaceID: String
    }
    enum CodingKeys: String, CodingKey { case nodeID = "nodeId", accumulator }
    let nodeID: String
    let accumulator: Accumulator
    var key: String { LaneCentroidCheckpoint.key(nodeID: nodeID, spaceID: accumulator.spaceID) }
}
