// codechi:test zit
// MerkleRollupTests+RoomRoot.swift
// The room-level Merkle root tests of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Part 1: Room-level Merkle root

    @Test("capture triggers room merkle root computation")
    func captureUpdatesRoomRoot() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await estate.capture(
            captureFrame(content: "hello world"), now: Date(timeIntervalSince1970: 1_700_000_000))
        // Capture defers the rollup off the write path; the deferred per-room
        // rollup (run by the encode drain in production) makes the tree current.
        try await estate.rollupRoomsForDrawers([drawer.id])

        let roomNodeId = UUID(uuidString: drawer.parentNodeId)!
        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)
        #expect(roomNode?.merkleRoot != nil)
        #expect(roomNode?.merkleRoot != MerkleRoot.empty)
    }

    @Test("room root changes when a second drawer is added")
    func roomRootChangesOnSecondCapture() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "first"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let roomNodeId = UUID(uuidString: d1.parentNodeId)!

        try await estate.rollupRoomsForDrawers([d1.id])
        let rootAfterFirst = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        let d2 = try await estate.capture(
            captureFrame(content: "second"), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.rollupRoomsForDrawers([d2.id])
        let rootAfterSecond = try await estate.nodeStore
            .getNode(id: roomNodeId)?.merkleRoot

        #expect(rootAfterFirst != rootAfterSecond)
    }

    @Test("room with no active drawers produces MerkleRoot.empty")
    func emptyRoomProducesEmptyRoot() async throws {
        let (estate, _) = try await makeEstate()
        let skel = try await NodeTestSkeleton.make()
        let emptyRoot = try await estate.computeRoomMerkleRoot(
            roomNodeId: skel.room.id)
        #expect(emptyRoot == MerkleRoot.empty)
    }

    @Test("room root is deterministic for same drawers")
    func roomRootDeterministic() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "alpha"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let roomNodeId = UUID(uuidString: d1.parentNodeId)!

        let root1 = try await estate.computeRoomMerkleRoot(
            roomNodeId: roomNodeId)
        let root2 = try await estate.computeRoomMerkleRoot(
            roomNodeId: roomNodeId)
        #expect(root1 == root2)
    }
}
