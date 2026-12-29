import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

/// One (container, lane) centroid: the running sum and counts of the lane's
/// members, never the members themselves. Each member is its own
/// `LaneMemberRow`, so the row stays the same size however many drawers the
/// container holds and a fold reads and writes only what its batch touches.
internal struct LaneCentroidCheckpoint: Codable {
    enum CodingKeys: String, CodingKey {
        case nodeID = "nodeId", modelID = "modelId", modelVersion, generation, incarnation, accumulator, arctic
    }
    let nodeID: String
    let modelID: String
    let modelVersion: String
    let generation: Int64
    /// Raised each time the lane restarts from nothing (emptied, retired on a
    /// new span generation, rebuilt). A member row belongs to the lane only
    /// while its incarnation equals this one, so a restart never has to find
    /// and delete the rows of the incarnation before it; they are inert and
    /// are deleted when a later fold of their source meets them.
    let incarnation: Int64
    var accumulator: IncrementalCentroid
    /// The Arctic tokens (`"<id>:<parent>:<content version>:<spans>"`) of the
    /// members that carry a content version. The legacy Arctic container
    /// checkpoint publishes their revision, which `queryContainerSignal`
    /// recomputes from today's drawers (`ContainerCohort.revision`).
    var arctic: SourceSetDigest
    var key: String { Self.key(nodeID: nodeID, spaceID: accumulator.spaceID) }
    /// Every lane checkpoint id starts with this; the legacy container
    /// checkpoints are keyed by bare node id and never match it.
    static let keyPrefix = "lane:"
    /// The checkpoint id of the (container, lane) pair; a keyed read computes it
    /// before the checkpoint exists. `nodeID` is the lowercased container UUID.
    static func key(nodeID: String, spaceID: String) -> String {
        keyPrefix + CorpusContentDigest.digest(Data((nodeID + "|" + spaceID).utf8))
    }
    /// The published container vector's revision: the member set's
    /// order-independent digest in this space (`IncrementalCentroid.revision`).
    var revision: String { accumulator.revision }
    /// The legacy Arctic container checkpoint's revision.
    var arcticRevision: String { arctic.revision(label: ContainerCohort.arcticRevisionLabel) }
}
