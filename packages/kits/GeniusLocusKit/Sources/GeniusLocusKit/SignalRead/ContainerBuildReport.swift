import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

public struct ContainerBuildReport: Sendable, Equatable {
    public let published: Int
    public let withheld: Int
    public let retired: Int
    public let modelID: String
    public let spanGeneration: Int64
}
