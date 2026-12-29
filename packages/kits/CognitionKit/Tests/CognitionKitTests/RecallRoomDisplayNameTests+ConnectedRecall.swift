// RecallRoomDisplayNameTests+ConnectedRecall.swift
//
// RecallRoomDisplayNameTests: the room display name on PreciseRecall and
// ConnectedRecall rows (anchor, walk-only, and unknown-parent walk rows).

import Testing
import Foundation
import GeniusLocusKit
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension RecallRoomDisplayNameTests {

    // MARK: - PreciseRecall

    @Test("PreciseRecall reports the parent node's display name as room")
    func preciseRecallRoomIsDisplayName() async throws {
        let matches = try await PreciseRecall.run(
            reads: await estateReads([Self.anchor]), handle: makeTestHandle(), query: Self.query,
            filter: .unconfirmed, limit: 10, pool: 30, now: Self.seedTime)
        let match = try #require(matches.first(where: { $0.id == Self.anchor.id }))
        #expect(match.room == "ledger")
    }

    // MARK: - ConnectedRecall

    @Test("ConnectedRecall anchor row carries the parent node's display name as room")
    func connectedRecallAnchorRoomIsDisplayName() async throws {
        let reads = await estateReads([Self.anchor])
        await reads.scriptRecallTunnels { _, _, _ in [] }
        await reads.scriptRecallAssociations { _ in [] }
        let matches = try await ConnectedRecall.run(
            reads: reads, handle: makeTestHandle(), query: Self.query, wing: Self.wing,
            filter: .unconfirmed, limit: 10, now: Self.seedTime)
        let match = try #require(matches.first(where: { $0.id == Self.anchor.id }))
        #expect(match.room == "ledger")
        #expect(match.source == "anchor" || match.source == "both")
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("ConnectedRecall walk-only row carries the display name of its own room")
    func connectedRecallWalkOnlyRoomIsDisplayName() async throws {
        try await withSharedCognitionLock {
            let f = try await openFixture()
            let anchor = try await captureDrawer(f, room: "ledger", Self.anchorContent)
            let bridge = try await captureDrawer(f, room: "hall", Self.bridgeContent)
            let target = try await captureDrawer(f, room: "archive", Self.targetContent)
            // Only the anchor is indexed. The bridge enters as a graph-lane
            // anchor neighbour. The target is two hops out, so it can enter the
            // result only through the walk.
            try await indexAnchor(f, anchor)
            try await registerLanes(f)
            try await link(f, from: anchor, room: "ledger", to: bridge, room: "hall")
            try await link(f, from: bridge, room: "hall", to: target, room: "archive")

            let matches = try await ConnectedRecall.run(
                kit: f.kit, handle: f.handle, query: Self.query, wing: Self.wing,
                filter: .unconfirmed, limit: 10, now: Self.seedTime)
            let walkOnly = try #require(matches.first(where: { $0.id == target.id }))
            #expect(walkOnly.source == "walk")
            #expect(walkOnly.room == "archive")
        }
    }

    // The orphan, reached from the bridge, is walk-only: GLK's anchor recall
    // is the BM25 hit (the anchor) and the graph lane's one-hop neighbour of
    // it (the bridge); the orphan is two hops out and indexed nowhere.
    @Test("ConnectedRecall walk-only row whose parent node is unknown gives an empty room")
    func connectedRecallUnknownParentRoomIsEmpty() async throws {
        let estate = [Self.anchor, Self.bridge, Self.orphan]
        let reads = await estateReads(estate)
        await reads.scriptRecallRequest { _, request in
            makeRecallResult(request: request, hits: fakeHydrated(
                [Self.anchor, Self.bridge], request.frame.hydrationLevel
            ).enumerated().map { rank, drawer in makeRecallHit(drawer, score: 1 / Float(61 + rank)) })
        }
        let tunnels = makeTestTunnels(
            [(Self.anchor.id, Self.bridge.id), (Self.bridge.id, Self.orphan.id)], wing: Self.wing)
        await reads.scriptRecallTunnels { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        }
        await reads.scriptRecallAssociations { _ in [] }
        // Every reached drawer passes the caller's unconfirmed filter.
        await reads.scriptHydrateMatchingFrame { _, ids, _, level in
            fakeHydrated(estate.filter { ids.contains($0.id) }, level)
        }

        let matches = try await ConnectedRecall.run(
            reads: reads, handle: makeTestHandle(), query: Self.query, wing: Self.wing,
            filter: .unconfirmed, limit: 10, now: Self.seedTime)
        let walkOnly = try #require(matches.first(where: { $0.id == Self.orphan.id }))
        #expect(walkOnly.source == "walk")
        #expect(walkOnly.room == "")
    }
}
