// codechi:test zit
// MerkleRollupTests+WingEstateCascade.swift
// The wing and estate cascade tests of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Part 2: Wing and estate cascade

    @Test("capture cascades merkle root to wing node")
    func captureCascadesToWing() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "test content"), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.rollupRoomsForDrawers([d1.id])
        let roomNodeId = UUID(uuidString: d1.parentNodeId)!
        let roomNode = try await estate.nodeStore.getNode(id: roomNodeId)!
        let wingNode = try await estate.nodeStore
            .getNode(id: roomNode.parentId!)

        #expect(wingNode?.merkleRoot != nil)
        #expect(wingNode?.merkleRoot != MerkleRoot.empty)
    }

    @Test("a drained batch across many wings leaves every root equal to the full recompute")
    func batchedRollupAcrossWingsEqualsFullRecompute() async throws {
        // The batch path folds the wing and estate steps once per batch
        // instead of once per container; the roots it leaves must be the
        // ones the bottom-up recompute produces.
        let (estate, _) = try await makeEstate()
        var ids: [String] = []
        for wing in 0..<6 {
            for room in 0..<2 {
                let d = try await estate.capture(captureFrame(
                    content: "wing \(wing) room \(room)", room: "R\(room)", wing: "W\(wing)"), now: Date(timeIntervalSince1970: 1_700_000_000))
                ids.append(d.id)
            }
        }
        try await estate.rollupRoomsForDrawers(ids)
        let batched = try await allMerkleRoots(estate)
        try await estate.recomputeAllMerkleRoots(now: Date(timeIntervalSince1970: 1_700_000_000))
        let recomputed = try await allMerkleRoots(estate)
        #expect(batched == recomputed)
        #expect(batched.count >= 1 + 6 + 12)
        let rootNode = try await estate.nodeStore.rootNode()
        #expect(rootNode?.merkleRoot != nil && rootNode?.merkleRoot != MerkleRoot.empty)
    }

    /// A lineage expunge whose members sit in two rooms rolls up both rooms:
    /// the roots it leaves are the ones the bottom-up recompute produces. The
    /// rollup set is the containers of the outcome's `scrubbedIDs` (LOCUSKIT_SPEC § 5 B-8b).
    @Test("a lineage expunge across two rooms rolls up every scrubbed room")
    func lineageExpungeRollsUpEveryScrubbedRoom() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let head = try await estate.capture(captureFrame(content: "head in W0", room: "R0", wing: "W0"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let sibling = try await estate.capture(captureFrame(content: "sibling in W1", room: "R1", wing: "W1"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let byID = { (id: String) in StoragePredicate.eq(Column(table: "drawers", name: "id"), .text(id)) }
        let lineage = try #require(try await storage.rowStore.query(table: "drawers", where: byID(head.id))
            .first?["lineageID"])
        _ = try await storage.rowStore.update(table: "drawers", values: ["lineageID": lineage], where: byID(sibling.id))

        let outcome = try await estate.expunge(rowID: head.id, reason: "cross-room expunge", confirmation: true,
                                               now: Date(timeIntervalSince1970: 1_700_000_002))
        #expect(outcome.scrubbedIDs == [head.id, sibling.id], "both members scrubbed")
        let after = try await allMerkleRoots(estate)
        try await estate.recomputeAllMerkleRoots(now: Date(timeIntervalSince1970: 1_700_000_100))
        #expect(after == (try await allMerkleRoots(estate)), "every scrubbed room was rolled up")
    }

    private func allMerkleRoots(_ estate: Estate) async throws -> [UUID: MerkleRoot] {
        var out: [UUID: MerkleRoot] = [:]
        let root = try await estate.nodeStore.rootNode()!
        out[root.id] = root.merkleRoot ?? MerkleRoot.empty
        for wing in try await estate.nodeStore.childNodes(parentId: root.id) {
            out[wing.id] = wing.merkleRoot ?? MerkleRoot.empty
            for room in try await estate.nodeStore.childNodes(parentId: wing.id) {
                out[room.id] = room.merkleRoot ?? MerkleRoot.empty
            }
        }
        return out
    }

    @Test("capture cascades merkle root to estate root node")
    func captureCascadesToEstateRoot() async throws {
        let (estate, _) = try await makeEstate()
        let d1 = try await estate.capture(
            captureFrame(content: "test content"), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.rollupRoomsForDrawers([d1.id])

        let rootNode = try await estate.nodeStore.rootNode()
        #expect(rootNode?.merkleRoot != nil)
        #expect(rootNode?.merkleRoot != MerkleRoot.empty)
    }

    @Test("two rooms in different wings produce different estate roots")
    func differentWingsProduceDifferentEstateRoots() async throws {
        let (estate, _) = try await makeEstate()

        let dA = try await estate.capture(
            captureFrame(content: "wing-a content", room: "Room1", wing: "WingA"), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.rollupRoomsForDrawers([dA.id])
        let rootAfterA = try await estate.nodeStore.rootNode()?.merkleRoot

        let dB = try await estate.capture(
            captureFrame(content: "wing-b content", room: "Room1", wing: "WingB"), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.rollupRoomsForDrawers([dB.id])
        let rootAfterB = try await estate.nodeStore.rootNode()?.merkleRoot

        #expect(rootAfterA != rootAfterB)
    }
}
