import Foundation
import QueueKit
import SubstrateTypes

public func makeFilesystemKit(root: URL, nodeID: Int32 = 1) throws -> QueueKit {
    try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: nodeID))
}
