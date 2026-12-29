// RecallFetchRowSetTests+Graph.swift
//
// RecallFetchRowSetTests: graph lane ranks (excluded neighbour, discovery order, tunnel
// id tie-break) and the full-lanes buffer (suite declared in RecallFetchRowSetTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import EngramLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallFetchRowSetTests {

    @Test("a frame-excluded graph neighbour holds no graph rank, low and high")
    func excludedGraphNeighbourHoldsNoRank() async throws {
        let fx = try await openEstate(owner: "fetch-row-set-graph", rows: Self.fixtureRows,
                                      tunnels: Self.fixtureTunnels)
        for effort in [CrossEncoderEffort.low, .high] {
            await fx.kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: nil))
            let f = try await fetch(fx, effort: effort)
            #expect(!f.graphHits.contains { $0.id == fx.ids[10] }, "\(effort): the excluded neighbour holds a graph rank")
            // The admitted neighbour's rank is the one it holds with no
            // excluded neighbour discovered ahead of it: the first.
            #expect(f.laneRanks[fx.ids[11]]?["graph"] == 1, "\(effort): row 11's graph rank")
            #expect(f.merged.idToIndex[fx.ids[10]] == nil, "\(effort): the excluded neighbour is a buffer row")
            let result = try await fx.kit.recall(fx.handle, request(directive: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
            #expect(result.laneRanks[fx.ids[11]]?["graph"] == 1)
            #expect(result.laneRanks[fx.ids[10]]?["graph"] == nil)
        }
    }

    @Test("the admitted graph neighbours rank in discovery order")
    func admittedGraphNeighboursRankInDiscoveryOrder() async throws {
        // Anchor 0; neighbours 1 (older) and 2 (newer), the tunnel to the
        // older one filed first. Discovery lists 1 then 2; the frame orders
        // newest first. The rank follows discovery: 1 first.
        let fx = try await openEstate(owner: "fetch-row-set-graph-order",
                                      rows: [RowSetRow(1, "kept"), RowSetRow(0, "kept"), RowSetRow(0, "kept")],
                                      tunnels: [(0, 1), (0, 2)])
        let f = try await fetch(fx, effort: .low)
        #expect(f.graphHits.map(\.id) == [fx.ids[1], fx.ids[2]])
    }

    @Test("tunnels filed in one instant rank by tunnel id")
    func tunnelsFiledInOneInstantRankByTunnelID() async throws {
        // Anchor 0 with eight tunnels filed at one instant: "tie-k" leads to
        // row k + 1, the tunnels stored from tie-7 down to tie-0. The batched
        // read sorts by filed time alone, and the in-memory store returns a
        // tie in Dictionary order, which follows the process's hash seed. The
        // fetch breaks the tie by tunnel id, so the rows rank 1 to 8; a fetch
        // without the tie-break matches that only by chance (about one in 8!). The KG store writes the tunnels table the
        // estate reads, with the id and filed time set.
        let rows = [RowSetRow(1, "kept")] + (0..<8).map { _ in RowSetRow(0, "kept") }
        let fx = try await openEstate(owner: "fetch-row-set-graph-tie", rows: rows, tunnels: [])
        let store = try await fx.kit.ensureKGStore(for: fx.handle, now: Self.t0)
        let filedAt = Self.t0.addingTimeInterval(100)
        for k in (0..<8).reversed() {
            try await store.addTunnel(Tunnel(id: "tie-\(k)", sourceWing: "kept", sourceRoom: "kept",
                sourceDrawerId: fx.ids[0], targetWing: "kept", targetRoom: "kept", targetDrawerId: fx.ids[k + 1],
                label: "row-set-tie-\(k)", addedBy: "recall-fetch-row-set", filedAt: filedAt))
        }
        let f = try await fetch(fx, effort: .low)
        #expect(f.graphHits.map(\.id) == Array(fx.ids[1...]))
    }

    // slow: full graph/lexical/Hamming caps require 672 distinct rows to expose a merge buffer that drops overflow candidates.
    @Test("a graph lane of 512 neighbours beside full lexical and Hamming lanes drops no row")
    func fullLanesDropNoRow() async throws {
        // 80 lexical rows (the low BM25 cut, max(80, 64)), the first 16 each
        // with 32 tunnels (the per-anchor cap) to their own neighbours: 512
        // neighbours (the total cap). 80 Hamming rows at distances 1 to 80
        // (the frontierK cut). No row is in two lanes, so the lane lists hold
        // 672 distinct rows; a buffer sized frontierK × 4 + cap + 10 (410)
        // would drop 262 of them in merge order.
        var rows = (0..<80).map { j in RowSetRow(1 + j % 5, "kept") }
        rows += (0..<512).map { _ in RowSetRow(0, "kept") }
        rows += (0..<80).map { j in RowSetRow(0, "kept", laneA: 1 + j) }
        let tunnels = (0..<512).map { n in (n / 32, 80 + n) }
        let fx = try await openEstate(owner: "fetch-row-set-full", rows: rows, tunnels: tunnels, throughVerb: false)
        let f = try await fetch(fx, effort: .low)
        #expect(f.graphHits.count == 512)
        #expect(f.bm25Hits.count == 80)
        #expect(f.vectorHits.count == Self.frontierK)
        let laneIDs = Set(f.locusSlice.map(\.id) + (f.graphHits + f.bm25Hits + f.vectorHits + f.denseHits).map(\.id))
        #expect(laneIDs.count == 672)
        #expect(f.merged.count == laneIDs.count, "the buffer holds every lane row")
        #expect(laneIDs.allSatisfy { f.merged.idToIndex[$0] != nil }, "a lane row was dropped")
        #expect(f.drawerIndex.count == 672, "the pool loads every lane row")
    }
}
