import Foundation
import QueueKit
import SubstrateTypes

public func makeFilesystemBackend(root: URL) throws -> FilesystemBackend {
    try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
}
