// codechi:test zit
import EngramLib
import Foundation
import SubstrateML
import SubstrateTypes
import Synchronization
import Testing
@testable import LocusKit

private final class RecomputeBudget: Sendable {
    let remaining: Mutex<Int>
    init(_ count: Int) { remaining = Mutex(count) }
    func take() -> Bool {
        remaining.withLock { count in
            guard count > 0 else { return false }
            count -= 1
            return true
        }
    }
}

extension MerkleRollupTests {
    private func recomputeSeed() async throws -> (Estate, [String]) {
        let (estate, _) = try await makeEstate()
        let seedTime = Date(timeIntervalSince1970: 1_700_000_000)
        var ids: [String] = []
        for wing in 0..<2 {
            for room in 0..<2 {
                let wingName = "Wing\(wing)"
                let roomName = "Room\(room)"
                let initial = try await estate.capture(
                    captureFrame(content: "direct \(wing) \(room)", room: roomName, wing: wingName), now: seedTime)
                ids.append(initial.id)
                let roomID = try #require(UUID(uuidString: initial.parentNodeId))
                let contents = ["first chest \(wing) \(room)", "second chest \(wing) \(room)"]
                let keys = contents.map { ChestPlacement.key(ContentFingerprint.fingerprint(of: $0)).hex }
                #expect(Set(keys).count == 2)
                for key in keys {
                    _ = try await estate.nodeStore.createChest(roomId: roomID, name: key, now: seedTime)
                }
                for content in contents {
                    let drawer = try await estate.capture(
                        captureFrame(content: content, room: roomName, wing: wingName), now: seedTime)
                    ids.append(drawer.id)
                }
            }
        }
        return (estate, ids)
    }

    private func recomputeTree(_ estate: Estate) async throws -> (nodes: [Node], walk: [UUID], firstWingCount: Int) {
        let root = try #require(try await estate.nodeStore.rootNode())
        var nodes = [root]
        var walk: [UUID] = []
        var firstWingCount = 0
        let wings = try await estate.nodeStore.childNodes(parentId: root.id)
        for (index, wing) in wings.enumerated() {
            nodes.append(wing)
            for room in try await estate.nodeStore.childNodes(parentId: wing.id) {
                let chests = try await estate.nodeStore.activeChests(roomId: room.id)
                nodes.append(contentsOf: chests)
                nodes.append(room)
                walk.append(contentsOf: chests.map(\.id))
                walk.append(room.id)
            }
            if index == 0 { firstWingCount = walk.count }
        }
        return (nodes, walk, firstWingCount)
    }

    @Test("recompute until stops between containers without writing higher roots")
    func recomputeUntilStopsMidway() async throws {
        let (estate, _) = try await recomputeSeed()
        let before = try await recomputeTree(estate)
        let count = before.firstWingCount + 1
        let budget = RecomputeBudget(count)
        let now = Date(timeIntervalSince1970: 1_700_000_500)
        let result = try await estate.recomputeAllMerkleRootsUntil(now: now) { budget.take() }
        #expect(!result.completed)
        #expect(result.finishedContainerIds == Array(before.walk.prefix(count)))
        let finished = Set(before.walk.prefix(count))
        let stoppedAt = try #require(before.nodes.first { $0.id == before.walk[count - 1] })
        #expect(stoppedAt.depth == 3)
        for node in before.nodes {
            let after = try #require(try await estate.nodeStore.getNode(id: node.id))
            if finished.contains(node.id) {
                let expected = node.depth == 3
                    ? try await estate.computeChestMerkleRoot(chestNodeId: node.id)
                    : try await estate.computeRoomMerkleRoot(roomNodeId: node.id)
                #expect(after.merkleRoot == expected)
                #expect(after.merkleRoot != node.merkleRoot)
                #expect(after.updatedAt == now)
                #expect(after.updatedAt != node.updatedAt)
            } else {
                #expect(after == node)
            }
        }
    }

    @Test("recompute until completion matches incremental and existing rollups")
    func recomputeUntilMatchesIncrementalAndExisting() async throws {
        let (estate, ids) = try await recomputeSeed()
        try await estate.rollupRoomsForDrawers(ids)
        let expected = try await recomputeTree(estate)
        let now = Date(timeIntervalSince1970: 1_700_000_500)
        for node in expected.nodes {
            #expect(node.merkleRoot != nil)
            try await estate.nodeStore.updateMerkleRoot(nodeId: node.id, merkleRoot: .empty, now: now)
        }
        let result = try await estate.recomputeAllMerkleRootsUntil(now: now) { true }
        #expect(result.completed)
        #expect(result.finishedContainerIds == expected.walk)
        for node in expected.nodes {
            #expect(try await estate.nodeStore.getNode(id: node.id)?.merkleRoot == node.merkleRoot)
        }
        try await estate.recomputeAllMerkleRoots(now: now)
        for node in expected.nodes {
            #expect(try await estate.nodeStore.getNode(id: node.id)?.merkleRoot == node.merkleRoot)
        }
    }

    @Test("recompute until immediate stop leaves every node unchanged")
    func recomputeUntilStopsImmediately() async throws {
        let (estate, _) = try await recomputeSeed()
        let before = try await recomputeTree(estate)
        let result = try await estate.recomputeAllMerkleRootsUntil(
            now: Date(timeIntervalSince1970: 1_700_000_500)) { false }
        #expect(!result.completed)
        #expect(result.finishedContainerIds.isEmpty)
        for node in before.nodes {
            #expect(try await estate.nodeStore.getNode(id: node.id) == node)
        }
    }
}
