import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// The node ids, by tree position, of every active room of `wing` (depth
    /// 2) and every active chest under those rooms (depth 3): the children a
    /// G5 containment edge may carry for that wing. Read from the estate's
    /// NodeStore: the active root, its active children (the wings), the one
    /// whose display name is `wing` (NodeStore I-NT-4 allows one active
    /// sibling per lookup name), then two levels of active children. The root
    /// and the wing nodes are never members, so a root→wing edge is excluded
    /// whatever the names are. Twin of the Rust
    /// `EstateCoordinator::wing_container_node_ids`. An estate with no root
    /// gives the empty set: no containment edge is kept.
    internal static func wingContainerNodeIds(
        in nodeStore: NodeStore, wing: String
    ) async throws -> Set<UUID> {
        var members = Set<UUID>()
        guard let root = try await nodeStore.rootNode() else { return members }
        for wingNode in try await nodeStore.childNodes(parentId: root.id)
        where wingNode.displayName == wing {
            for room in try await nodeStore.childNodes(parentId: wingNode.id) {
                for chest in try await nodeStore.childNodes(parentId: room.id) {
                    members.insert(chest.id)
                }
                members.insert(room.id)
            }
        }
        return members
    }
}
