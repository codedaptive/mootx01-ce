// codechi:test zit
// MerkleRollupTests+RecomputeExpungeWithdraw.swift
// The full recompute, expunge and withdraw rollup tests of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Part 4: Full recompute

    @Test("recomputeAllMerkleRoots produces same result as incremental")
    func fullRecomputeMatchesIncremental() async throws {
        let (estate, _) = try await makeEstate()
        let dA = try await estate.capture(
            captureFrame(content: "recompute test A"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let dB = try await estate.capture(
            captureFrame(content: "recompute test B", room: "Room2"), now: Date(timeIntervalSince1970: 1_700_000_000))

        // Capture defers rollup; the deferred per-room rollup writes the room root.
        try await estate.rollupRoomsForDrawers([dA.id, dB.id])
        let rootAfterIncremental = try await estate.nodeStore
            .rootNode()?.merkleRoot

        let now = Date(timeIntervalSince1970: 5000)
        try await estate.recomputeAllMerkleRoots(now: now)

        let rootAfterFull = try await estate.nodeStore
            .rootNode()?.merkleRoot

        #expect(rootAfterIncremental == rootAfterFull)
    }

    @Test("recomputeAllMerkleRoots on empty estate sets empty roots")
    func fullRecomputeEmptyEstate() async throws {
        let (estate, _) = try await makeEstate()
        let now = Date(timeIntervalSince1970: 4000)
        try await estate.recomputeAllMerkleRoots(now: now)

        let rootNode = try await estate.nodeStore.rootNode()
        #expect(rootNode?.merkleRoot == MerkleRoot.empty)
    }

    // MARK: - Expunge triggers rollup

    @Test("expunge updates the room merkle root")
    func expungeUpdatesRoomRoot() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "will expunge"), now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await estate.capture(
            captureFrame(content: "will stay"), now: Date(timeIntervalSince1970: 1_700_000_000))

        let roomNodeId = UUID(uuidString: d1.parentNodeId)!
        let rootBefore = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        _ = try await estate.expunge(rowID: d1.id, reason: "test", confirmation: true, now: TestInstant.now)

        let rootAfter = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        // Expunge tombstones the row, removing it from the active set.
        #expect(rootBefore != rootAfter)
    }

    // MARK: - Withdraw rollup is idempotent

    @Test("withdraw triggers rollup and root changes (withdrawn drawer excluded from snapshot)")
    func withdrawRollupChangesRoot() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "will withdraw"), now: Date(timeIntervalSince1970: 1_700_000_000))

        let roomNodeId = UUID(uuidString: d1.parentNodeId)!
        // Capture defers rollup — establish the post-capture root explicitly.
        try await estate.rollupRoomsForDrawers([d1.id])
        let rootBefore = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        try await estate.withdraw(rowID: d1.id, now: TestInstant.now)

        let rootAfter = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        // Withdrawn drawers (state 18) are excluded from the room's leaf hashes,
        // so the room root changes once the drawer is withdrawn.
        #expect(rootBefore != nil)
        #expect(rootBefore != rootAfter,
                "WS2-F1: withdraw must remove the drawer from the Merkle snapshot")
    }
}
