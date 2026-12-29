import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateLib
import SubstrateTypes
import SubstrateKernel

extension Estate {
    /// The chest (when the write landed in one) and the room: returns the
    /// room's wing so the caller can fold the levels above, nil when the
    /// container or its parent chain is missing.
    func rollupRoomSubtree(containerNodeId: UUID, now: Date) async throws -> UUID? {
        // ADR-027 D1: a chest carries its own root. When the write landed in
        // a chest, hash that chest first (one container, not the room), then
        // fold the room over its chests' stored roots.
        guard let container = try await nodeStore.getNode(id: containerNodeId) else {
            rollupLog.warning("MerkleRollup: container node \(containerNodeId) not found")
            return nil
        }
        let roomNodeId: UUID
        if container.depth == NodeStore.chestDepth, let chestRoom = container.parentId {
            let chestRoot = try await computeChestMerkleRoot(chestNodeId: container.id)
            try await nodeStore.updateMerkleRoot(nodeId: container.id, merkleRoot: chestRoot, now: now)
            roomNodeId = chestRoom
        } else {
            roomNodeId = container.id
        }
        // Room root — the room's direct drawers and its chests' roots.
        let roomRoot = try await computeRoomMerkleRoot(roomNodeId: roomNodeId)
        try await nodeStore.updateMerkleRoot(
            nodeId: roomNodeId,
            merkleRoot: roomRoot,
            now: now
        )
        guard let roomNode = try await nodeStore.getNode(id: roomNodeId),
              let wingNodeId = roomNode.parentId else {
            rollupLog.warning("MerkleRollup: room node \(roomNodeId) not found or has no parent")
            return nil
        }
        return wingNodeId
    }

    /// Wing root — hash over the room roots in this wing.
    func rollupWingRoot(wingNodeId: UUID, now: Date) async throws {
        let wingRoot = try await computeWingMerkleRoot(wingNodeId: wingNodeId)
        try await nodeStore.updateMerkleRoot(
            nodeId: wingNodeId,
            merkleRoot: wingRoot,
            now: now
        )
    }

    /// Estate root — hash over the wing roots.
    func rollupEstateRoot(now: Date) async throws {
        guard let rootNode = try await nodeStore.rootNode() else {
            rollupLog.warning("MerkleRollup: estate root node not found")
            return
        }
        let estateRoot = try await computeEstateOrWingMerkleRoot(parentNodeId: rootNode.id)
        try await nodeStore.updateMerkleRoot(
            nodeId: rootNode.id,
            merkleRoot: estateRoot,
            now: now
        )
    }
}
