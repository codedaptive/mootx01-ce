import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

internal struct ContainerCheckpoint: Codable {
    let nodeID: String
    let modelID: String
    let spanGeneration: Int64
    let revision: String
    let sum: [Float]
    let spanCount: Int
    /// Members of the Arctic lane; the query compares it with today's cohort.
    let distinctSourceCount: Int
}
