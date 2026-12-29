// RecallFetchHammingTests+Cuts.swift
// RecallFetchHammingTests: the shared fixture, the Hamming cut and the pool rows beyond a lane's cut (suite declared in RecallFetchHammingTests.swift).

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

extension RecallFetchHammingTests {
    @Test("a filtered frame with a live Hamming lane gives the cross-port fixture, both picks, low and high")
    func filteredHammingMatchesSharedFixture() async throws {
        let fx = try await openEstate(owner: "fetch-hamming-filtered", keptMatches: 0)
        var lines: [String] = []
        for (pick, effort) in Self.combos { lines += try await comboTranscript(fx, pick: pick, effort: effort) }
        let text = lines.joined(separator: "\n") + "\n"
        let name = "recall_fetch_hamming_filtered_fixture.txt"
        if let dir = ProcessInfo.processInfo.environment["GLK_FETCH_HAMMING_RECORD_DIR"], !dir.isEmpty {
            try text.write(to: URL(fileURLWithPath: dir).appendingPathComponent(name), atomically: true, encoding: .utf8)
            return
        }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/\(name)")
        let recorded = try String(contentsOf: url, encoding: .utf8)
        #expect(text == recorded)
    }

    @Test("a frame-excluded row holds no Hamming rank and no place in the Hamming cut, low and high")
    func excludedRowHoldsNoHammingRank() async throws {
        let fx = try await openEstate(owner: "fetch-hamming-excluded", keptMatches: 0)
        // The kept vector rows nearest first: the admissible Hamming order.
        let expected = fx.distances.filter { fx.rooms[$0.key] == "kept" }
            .sorted { $0.value < $1.value }.prefix(Self.frontierK).map(\.key)
        for effort in [CrossEncoderEffort.low, .high] {
            await fx.kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: nil))
            let f = try await fetch(fx, effort: effort)
            let cut = f.vectorHits.map(\.id)
            #expect(cut.allSatisfy { fx.rooms[$0] == "kept" }, "\(effort): an excluded row holds a Hamming rank")
            #expect(cut == Array(expected), "\(effort): the Hamming cut is the admissible rows' nearest \(Self.frontierK)")
            #expect(f.laneRanks.allSatisfy { $0.value["hamming"] == nil || fx.rooms[$0.key] == "kept" })
            let result = try await fx.kit.recall(fx.handle, request(directive: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
            #expect(result.laneRanks.allSatisfy { $0.value["hamming"] == nil || fx.rooms[$0.key] == "kept" },
                    "\(effort): a reported hamming rank belongs to an admissible row")
        }
    }

    @Test("a failed pool load drops no Hamming row and records pool.getDrawers")
    func failedPoolLoadKeepsHammingRows() async throws {
        struct Forced: Error {}
        let fx = try await openEstate(owner: "fetch-hamming-forced", keptMatches: 0)
        await fx.kit._inject(poolGetDrawersError: Forced())
        let f = try await fetch(fx, effort: .low)
        #expect(f.degradedStages.contains("pool.getDrawers"))
        #expect(f.reads.poolLoads == 0)
        // Admissibility unknown: the Hamming cut is the nearest 80 of every
        // row, the 60 dropped ones first.
        let nearest = fx.distances.sorted { $0.value < $1.value }.prefix(Self.frontierK).map(\.key)
        #expect(f.vectorHits.map(\.id) == Array(nearest))
        #expect(f.vectorHits.filter { fx.rooms[$0.id] == "dropped" }.count == 60)
    }

    // slow: 220 admitted rows cross both shipping lane cuts, and both effort levels must score every admitted pool row, including beyond-cut rows.
    @Test("a row ranked beyond a lane's cut is a pool row and is scored, low and high")
    func beyondCutRowIsAPoolRow() async throws {
        // 120 kept lexical matches: the low BM25 cut (80) leaves 40 admissible
        // lexical rows beyond it; the Hamming cut (80) leaves 20 kept vector
        // rows beyond it at every level. The pool is every lane's proposals
        // before the caps (GENIUSLOCUSKIT_SPEC § Pool ceiling),
        // so those rows stay pool rows with no lane rank. The
        // cross-encoder pool and head are raised to the ceiling (512), above
        // the 220 admissible rows, so the scored set is every admissible pool
        // row. Spans ask for 64 (clamped to the profile's) so a long row's
        // windows still carry its tag.
        let fx = try await openEstate(owner: "fetch-hamming-beyond-cut", keptMatches: 120)
        try await fx.kit.provisionCrossEncoderLimits(pool: 512, head: 512, spans: 64, for: fx.handle)
        for effort in [CrossEncoderEffort.low, .high] {
            await fx.kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: nil))
            let cap = RecallSettings.bm25ListCap(effort: effort, frontierK: Self.frontierK)
            let f = try await fetch(fx, effort: effort)
            #expect(f.bm25Hits.count == min(cap, 120))
            #expect(f.vectorHits.count == Self.frontierK)
            let beyondLexical = Set(f.lexicalRankByID.filter { $0.value > cap }.map(\.key))
            let beyondHamming = Set(fx.distances.filter { fx.rooms[$0.key] == "kept" && $0.value > 60 + Self.frontierK }
                .map(\.key))
            #expect(beyondLexical.count == max(120 - cap, 0))
            #expect(beyondHamming.count == 100 - Self.frontierK)
            #expect(beyondLexical.union(beyondHamming).isSubset(of: Set(f.drawerIndex.keys)),
                    "\(effort): a row beyond a lane's cut stays a pool row")
            #expect(f.drawerIndex.keys.allSatisfy { fx.rooms[$0] == "kept" }, "\(effort): an excluded row is a pool row")
            #expect(beyondHamming.allSatisfy { f.laneRanks[$0]?["hamming"] == nil },
                    "\(effort): a row beyond the Hamming cut holds no hamming lane rank")
            let log = HammingScoreLog()
            await fx.kit.registerPairScorer(HammingPairScorer(log: log), for: fx.handle)
            let result = try await fx.kit.recall(fx.handle, request(directive: .apply(reason: "fetch-hamming")), now: Date(timeIntervalSince1970: 1_800_000_000))
            #expect(result.hits.allSatisfy { fx.rooms[$0.id] == "kept" }, "\(effort): a hit is an admissible row")
            // The scored set is every admissible pool row.
            let scored = await log.tags.sorted()
            let expectedScored = Set(f.drawerIndex.keys.map { fx.tags[$0] ?? "untagged" }).sorted()
            #expect(scored == expectedScored, "\(effort): the cross-encoder pool is every admissible pool row")
        }
    }
}
