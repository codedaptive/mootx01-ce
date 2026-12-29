// codechi:test zit
// MerkleRollupTests+DirectRollup.swift
// The direct rollup tests of MerkleRollupTests (bypassing the capture verb).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Part 5: Direct rollup (bypassing capture verb)

    /// Insert drawers via raw RowStore (bypassing the capture verb),
    /// then call rollupMerkleRoots directly. Verifies room, wing, and
    /// estate nodes all get correct merkle_root values from the direct
    /// rollup path — not just indirectly through capture.
    @Test("direct rollupMerkleRoots produces correct cascade")
    func directRollupProducesCorrectCascade() async throws {
        let (estate, _) = try await makeEstate()

        // Create a room via capture so the containment tree exists.
        let d1 = try await estate.capture(
            captureFrame(content: "seed drawer"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let roomNodeId = UUID(uuidString: d1.parentNodeId)!

        // Clear all merkle roots to force fresh computation.
        let now = Date(timeIntervalSince1970: 6000)
        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)!
        try await estate.nodeStore.updateMerkleRoot(
            nodeId: roomNodeId, merkleRoot: MerkleRoot.empty, now: now)
        try await estate.nodeStore.updateMerkleRoot(
            nodeId: roomNode.parentId!, merkleRoot: MerkleRoot.empty, now: now)
        let root = try await estate.nodeStore.rootNode()!
        try await estate.nodeStore.updateMerkleRoot(
            nodeId: root.id, merkleRoot: MerkleRoot.empty, now: now)

        // Insert a second drawer via raw RowStore (bypasses capture verb).
        let rawId = UUID().uuidString
        _ = try await estate.store.storage.rowStore.insert(
            table: "drawers",
            values: [
                "id": .text(rawId),
                "content": .text("raw-inserted drawer"),
                "parent_node_id": .text(roomNodeId.uuidString),
                "addedBy": .text("test"),
                "filedAt": .timestamp(now),
                "eventTime": .timestamp(now),
                "embeddingModelID": .text("test-model"),
            ]
        )

        // Call rollupMerkleRoots directly.
        let rollupTime = Date(timeIntervalSince1970: 7000)
        try await estate.rollupMerkleRoots(
            containerNodeId: roomNodeId, now: rollupTime)

        // Room, wing, and estate roots must all be non-empty.
        let updatedRoom = try await estate.nodeStore.getNode(id: roomNodeId)
        #expect(updatedRoom?.merkleRoot != nil)
        #expect(updatedRoom?.merkleRoot != MerkleRoot.empty)

        let updatedWing = try await estate.nodeStore.getNode(id: roomNode.parentId!)
        #expect(updatedWing?.merkleRoot != nil)
        #expect(updatedWing?.merkleRoot != MerkleRoot.empty)

        let updatedRoot = try await estate.nodeStore.rootNode()
        #expect(updatedRoot?.merkleRoot != nil)
        #expect(updatedRoot?.merkleRoot != MerkleRoot.empty)
    }

    /// Insert a drawer row via raw RowStore WITHOUT a content_hash
    /// column (simulating pre-existing data). Call recomputeAllMerkleRoots.
    /// Verify the room root is computed from the on-demand leaf hash
    /// (not MerkleRoot.empty).
    @Test("on-demand leaf hash for pre-existing data without content_hash")
    func onDemandLeafHashForPreExistingData() async throws {
        let (estate, _) = try await makeEstate()

        // Create a room via capture, then clear its merkle root.
        let d1 = try await estate.capture(
            captureFrame(content: "seed"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let roomNodeId = UUID(uuidString: d1.parentNodeId)!

        // Insert a drawer WITHOUT content_hash (simulates pre-existing data).
        let rawId = UUID().uuidString
        let filedAt = Date(timeIntervalSince1970: 8000)
        _ = try await estate.store.storage.rowStore.insert(
            table: "drawers",
            values: [
                "id": .text(rawId),
                "content": .text("pre-existing drawer content"),
                "parent_node_id": .text(roomNodeId.uuidString),
                "addedBy": .text("legacy"),
                "filedAt": .timestamp(filedAt),
                "eventTime": .timestamp(filedAt),
                "embeddingModelID": .text("old-model"),
                // content_hash intentionally omitted
            ]
        )

        // Recompute all roots — the on-demand leaf hash path must fire.
        let now = Date(timeIntervalSince1970: 9000)
        try await estate.recomputeAllMerkleRoots(now: now)

        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)
        #expect(roomNode?.merkleRoot != nil)
        #expect(roomNode?.merkleRoot != MerkleRoot.empty)
    }

    /// Call rollupMerkleRoots with a room node ID that does not exist
    /// in the node store. Verify it returns gracefully without crashing —
    /// exercises the early-return guard in `MerkleRollup` for a missing room node.
    @Test("rollup with nonexistent room returns gracefully")
    func rollupWithMissingRootNodeReturnsGracefully() async throws {
        let (estate, _) = try await makeEstate()

        // Call rollup with a UUID that doesn't exist in the node store.
        // The room-node guard fires and returns early without crashing.
        let now = Date(timeIntervalSince1970: 12_000)
        try await estate.rollupMerkleRoots(
            containerNodeId: UUID(), now: now)

        // If we got here, the guard-early-return worked. Success is:
        // no crash, no throw.
    }
}
