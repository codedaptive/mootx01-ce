// RecallFetchOrderTests+FrameGates.swift
// RecallFetchOrderTests: the unfiltered and filtered transcript gates, frame exclusion and withheld counts (suite declared in RecallFetchOrderTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import EngramLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallFetchOrderTests {
    // slow: all four pick/effort combinations must match the recorded full-corpus rank, score, hit and report transcript.
    @Test("an unfiltered frame equals the output recorded before the change, both picks, low and high")
    func unfilteredMatchesRecorded() async throws {
        let text = try await transcript(owner: "fetch-order-unfiltered", withDropped: false,
                                        frameLabel: "unfiltered", chain: [], withHits: true)
        try check(text, folder: "Fixtures", name: "recall_fetch_order_unfiltered_swift.txt")
    }

    // slow: the full corpus and all four pick/effort combinations determine the shared cross-port rank/score/report transcript.
    @Test("a filtered frame gives the cross-port fixture's lexical ranks, cut, scored set and report, both picks, low and high")
    func filteredMatchesSharedFixture() async throws {
        let text = try await transcript(owner: "fetch-order-filtered", withDropped: true,
                                        frameLabel: "kept-only", chain: Self.keptOnly, withHits: false)
        try check(text, folder: "Conformance", name: "recall_fetch_filtered_frame_fixture.txt")
    }

    /// The structural tests' kept matches: more than the low cut (80), so the
    /// cut drops admissible rows at low and keeps them all at high (256).
    private static let wideKeptMatches = 120

    // slow: 120 kept matches cross the shipping low/high cuts in the full golden-input lexical corpus while excluded matches remain rankless.
    @Test("a frame-excluded row holds no lexical rank and no place in the BM25 cut, low and high")
    func excludedRowHoldsNoLexicalRank() async throws {
        let (kit, handle, _, rooms) = try await openEstate(
            owner: "fetch-order-excluded", withDropped: true, keptMatchCount: Self.wideKeptMatches)
        for effort in [CrossEncoderEffort.low, .high] {
            let cap = RecallSettings.bm25ListCap(effort: effort, frontierK: Self.frontierK)
            let f = try await kit.planAndFetchUnionBest(
                handle, request(Self.keptOnly, directive: nil), frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
            #expect(f.reads.frameScans == 0, "a room frame under a question scans nothing")
            #expect(f.lexicalRankByID.keys.allSatisfy { rooms[$0] == "kept" }, "\(effort): an excluded row holds a lexical rank")
            #expect(f.lexicalScoreByID.keys.allSatisfy { rooms[$0] == "kept" })
            #expect(f.lexicalRankByID.count == Self.wideKeptMatches)
            #expect(f.lexicalRankByID.values.sorted() == Array(1...Self.wideKeptMatches), "ranks are 1...n over the admissible rows")
            let byRank = f.lexicalRankByID.sorted { $0.value < $1.value }.map(\.key)
            #expect(f.bm25Hits.count == min(cap, Self.wideKeptMatches))
            #expect(f.bm25Hits.map(\.id) == Array(byRank.prefix(cap)), "\(effort): the cut is the admissible rows' first \(cap)")
            #expect(f.reads.poolLoads == 1, "one frame-matched load of the pool decides admissibility")
        }
    }

    // slow: the full golden-input lexical corpus keeps its BM25 statistics while one additional restricted match must be counted and withheld.
    @Test("a lexical match the frame withholds counts in withheldBySensitivity under an unscoped question")
    func withheldLexicalMatchIsCounted() async throws {
        let (kit, handle, tags, _) = try await openEstate(
            owner: "fetch-order-withheld", withDropped: false, withRestricted: true)
        let restrictedTag = "tag\(Self.rows(withDropped: false, withRestricted: true).count - 1)zz"
        let result = try await kit.recall(handle, request([], directive: nil), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(!result.hits.contains { tags[$0.id] == restrictedTag }, "the restricted row never surfaces")
        #expect(result.withheldBySensitivity == 1, "the one withheld lexical match is the question's withheld count")
    }

    // slow: the shared golden-input lexical corpus plus its restricted match exercises failed admissibility counting without changing the lexical supply.
    @Test("a failed pool load leaves the withheld count unknown, reported as zero")
    func failedPoolLoadLeavesWithheldCountUnknown() async throws {
        struct Forced: Error {}
        let (kit, handle, _, _) = try await openEstate(
            owner: "fetch-order-withheld-pool", withDropped: false, withRestricted: true)
        await kit._inject(poolGetDrawersError: Forced())
        let result = try await kit.recall(handle, GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .allowDegraded, queryText: Self.query, origin: .internal), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(result.degradedStages.contains("pool.getDrawers"))
        // The pool load is the one frame-matched read that decides admissibility
        // and counts the withheld rows (GENIUSLOCUSKIT_SPEC § Pool ceiling, Bob's
        // ruling M-R1 B); when it fails nothing was counted.
        #expect(result.withheldBySensitivity == 0, "a failed pool load counts no withheld row")
    }

    // slow: all 107 lexical matches in the full golden-input corpus retain their ranks, including 60 excluded-room matches, when the pool load fails.
    @Test("a failed pool load drops no lexical row and records pool.getDrawers")
    func failedPoolLoadDropsNothing() async throws {
        struct Forced: Error {}
        let (kit, handle, _, rooms) = try await openEstate(owner: "fetch-order-forced", withDropped: true)
        await kit._inject(poolGetDrawersError: Forced())
        let cap = RecallSettings.bm25ListCap(effort: .low, frontierK: Self.frontierK)
        let f = try await kit.planAndFetchUnionBest(
            handle, request(Self.keptOnly, directive: nil), frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
        #expect(f.degradedStages.contains("pool.getDrawers"))
        #expect(f.transientFailure, "a degraded fetch is never cached")
        #expect(f.reads.poolLoads == 0)
        // Admissibility unknown: every lexical match keeps its rank, the
        // dropped ones included.
        #expect(f.lexicalRankByID.count == Self.keptMatches + 60)
        #expect(f.lexicalRankByID.keys.contains { rooms[$0] == "dropped" })
    }
}
