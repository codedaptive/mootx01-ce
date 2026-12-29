// RecallRoomDisplayNameTests+Recipes.swift
//
// RecallRoomDisplayNameTests: the room display name on ShapedRecall,
// WalkRecall, ScopedRecall and TemporalRecall rows ("" when the node is unknown).

import Testing
import Foundation
import GeniusLocusKit
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit

extension RecallRoomDisplayNameTests {

    // MARK: - Recipes that read the room display name from the hit ("" when unknown)
    //
    // Each fixture below holds an indexed anchor in room "ledger" and an
    // indexed orphan whose parentNodeId names no node. Both match the query,
    // so both are recall hits. The anchor's row must carry "ledger" and the
    // orphan's row "".

    /// Asserts the anchor row carries "ledger" and the orphan row "".
    private func expectRooms(_ rows: [(id: String, room: String)],
                             anchor: Drawer, orphan: Drawer) throws {
        let anchorRow = try #require(rows.first(where: { $0.id == anchor.id }))
        let orphanRow = try #require(rows.first(where: { $0.id == orphan.id }))
        #expect(anchorRow.room == "ledger")
        #expect(orphanRow.room == "")
    }

    @Test("ShapedRecall balanced rows carry the display name, empty for an unknown node")
    func shapedBalancedRoomIsDisplayName() async throws {
        let out = try await ShapedRecall().run(
            input: .init(query: Self.query, preset: "balanced", filter: .unconfirmed,
                         limit: 10, now: Self.seedTime),
            estate: makeTestHandle(), reads: await estateReads([Self.anchor, Self.orphanHit]),
            kit: GeniusLocusKit())
        try expectRooms(out.matches.map { ($0.id, $0.room) }, anchor: Self.anchor, orphan: Self.orphanHit)
    }

    @Test("ShapedRecall session_hybrid rows carry the display name, empty for an unknown node")
    func shapedSessionHybridRoomIsDisplayName() async throws {
        let rows = [Self.anchor, Self.orphanHit]
        var recipe = ShapedRecall()
        recipe.hybridRecallHook = fakeHybridRecall(rows, scoring: .indexed)
        let out = try await recipe.run(
            input: .init(query: Self.query, preset: "session_hybrid", filter: .unconfirmed,
                         limit: 10, now: Self.seedTime),
            estate: makeTestHandle(), reads: await estateReads(rows), kit: GeniusLocusKit())
        try expectRooms(out.matches.map { ($0.id, $0.room) }, anchor: Self.anchor, orphan: Self.orphanHit)
    }

    // The estate provisions no centroid signal, so the routed read reports it
    // missing and the recipe falls back to its balanced source recall.
    @Test("ShapedRecall assisted rows carry the display name, empty for an unknown node")
    func shapedAssistedRoomIsDisplayName() async throws {
        let reads = await estateReads([Self.anchor, Self.orphanHit])
        await reads.scriptQuerySignal { _, request in
            SignalReadResult(items: [], readReceipt: SignalReadReceipt(
                requestedSignal: request.signal, scope: request.signal.scope, availability: "missing"))
        }
        let out = try await ShapedRecall().runAssisted(
            query: Self.query, preset: "routed", scope: .estate, filter: .unconfirmed,
            limit: 10, now: Self.seedTime, estate: makeTestHandle(), reads: reads)
        try expectRooms(out.output.matches.map { ($0.id, $0.room) }, anchor: Self.anchor, orphan: Self.orphanHit)
    }

    /// Runs the walk over the anchor and the orphan hit, Stage 1's hybrid
    /// recall over the same rows.
    private func walk(filter: LocusKit.Filter) async throws -> WalkRecallOutcome {
        let rows = [Self.anchor, Self.orphanHit]
        var shaped = ShapedRecall()
        shaped.hybridRecallHook = fakeHybridRecall(rows, scoring: .indexed)
        return try await WalkRecall.run(
            reads: await estateReads(rows), kit: GeniusLocusKit(), shaped: shaped, handle: makeTestHandle(),
            query: Self.query, filter: filter, limit: 10, now: Self.seedTime)
    }

    @Test("WalkRecall Stage 1 row carries the display name")
    func walkStage1RoomIsDisplayName() async throws {
        // One admissible drawer gives one Stage 1 row, which stops the walk.
        let out = try await walk(filter: .all([.unconfirmed, .idIn([Self.anchor.id])]))
        #expect(out.stage == .stage1SessionHybrid)
        let row = try #require(out.matches.first(where: { $0.id == Self.anchor.id }))
        #expect(row.room == "ledger")
    }

    @Test("WalkRecall Stage 1 row whose parent node is unknown gives an empty room")
    func walkStage1UnknownRoomIsEmpty() async throws {
        let out = try await walk(filter: .all([.unconfirmed, .idIn([Self.orphanHit.id])]))
        #expect(out.stage == .stage1SessionHybrid)
        let row = try #require(out.matches.first(where: { $0.id == Self.orphanHit.id }))
        #expect(row.room == "")
    }

    // The cue search (corpus lanes only) and the question search both answer
    // with the BM25 hits, the question search inside the scope's id set. The
    // estate holds no fact and no tunnel.
    @Test("ScopedRecall rows carry the display name, empty for an unknown node")
    func scopedRoomIsDisplayName() async throws {
        let reads = await estateReads([Self.anchor, Self.orphanHit])
        await reads.scriptFactsNearest { _, _, _ in [] }
        await reads.scriptFactsMatchingText { _, _, _ in [] }
        await reads.scriptMemoriesForFacts { _, _, _ in [:] }
        await reads.scriptActiveTunnels { _, _, _, _ in [] }
        // No wing: the orphan's node is unknown, so a wing filter would drop it.
        let matches = try await ScopedRecall.run(
            reads: reads, handle: makeTestHandle(), cue: Self.query, query: Self.query,
            filter: .unconfirmed, wing: "", limit: 10, now: Self.seedTime)
        try expectRooms(matches.map { ($0.id, $0.room) }, anchor: Self.anchor, orphan: Self.orphanHit)
    }

    @Test("TemporalRecall rows carry the display name, empty for an unknown node")
    func temporalRoomIsDisplayName() async throws {
        let out = try await TemporalRecall.run(
            reads: await estateReads([Self.anchor, Self.orphanHit]), handle: makeTestHandle(),
            query: Self.query, filter: .unconfirmed, limit: 10, now: Self.seedTime)
        try expectRooms(out.matches.map { ($0.id, $0.room) }, anchor: Self.anchor, orphan: Self.orphanHit)
    }
}
