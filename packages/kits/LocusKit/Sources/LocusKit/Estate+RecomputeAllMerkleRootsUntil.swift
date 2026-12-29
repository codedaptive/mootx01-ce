import Foundation
import OSLog

extension Estate {
    public func recomputeAllMerkleRootsUntil(
        now: Date,
        shouldContinue: @Sendable () -> Bool
    ) async throws -> RecomputeOutcome {
        guard let rootNode = try await nodeStore.rootNode() else {
            rollupLog.warning("recomputeAllMerkleRoots: estate root node not found")
            return RecomputeOutcome(completed: true, finishedContainerIds: [])
        }

        let wings = try await nodeStore.childNodes(parentId: rootNode.id)
        var finished: [UUID] = []
        for wing in wings {
            for room in try await nodeStore.childNodes(parentId: wing.id) {
                for chest in try await nodeStore.activeChests(roomId: room.id) {
                    guard shouldContinue() else {
                        return RecomputeOutcome(completed: false, finishedContainerIds: finished)
                    }
                    let chestRoot = try await computeChestMerkleRoot(chestNodeId: chest.id)
                    try await nodeStore.updateMerkleRoot(nodeId: chest.id, merkleRoot: chestRoot, now: now)
                    finished.append(chest.id)
                }
                guard shouldContinue() else {
                    return RecomputeOutcome(completed: false, finishedContainerIds: finished)
                }
                let roomRoot = try await computeRoomMerkleRoot(roomNodeId: room.id)
                try await nodeStore.updateMerkleRoot(nodeId: room.id, merkleRoot: roomRoot, now: now)
                finished.append(room.id)
            }
        }

        for wing in wings {
            let wingRoot = try await computeWingMerkleRoot(wingNodeId: wing.id)
            try await nodeStore.updateMerkleRoot(nodeId: wing.id, merkleRoot: wingRoot, now: now)
        }
        let estateRoot = try await computeEstateOrWingMerkleRoot(parentNodeId: rootNode.id)
        try await nodeStore.updateMerkleRoot(nodeId: rootNode.id, merkleRoot: estateRoot, now: now)
        return RecomputeOutcome(completed: true, finishedContainerIds: finished)
    }
}
