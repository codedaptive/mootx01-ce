// LaneListFusionDeterminismTests.swift
// LaneListFusionDeterminismTests: lane-list fusion through the Ranker.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - Lane-list fusion through the Ranker (determinism, R(b) precedence)

/// Verifies that the hybrid / corpus-only fusion (`fuseLaneLists`, the
/// Ranker's `rrf` formula) breaks equal-score ties by content-derived key,
/// not by drawer UUID. Drawer UUIDs are freshly minted on each estate import,
/// so UUID-only tiebreaks produce different rank assignments across replay runs
/// for items with identical BM25 and vector scores — the root cause of the
/// `meanStaleInTopK` drift this suite guards against.
@Suite("Lane-list fusion determinism (MXE-JI-7)", .scratchDirectory)
struct LaneListFusionDeterminismTests {
    private static func neutral(_ key: String) -> Float { 1.0 }

    /// Simulates two replay runs that carry the same logical content under
    /// different drawer UUIDs. Equal fused scores (items appear in opposite
    /// rank positions across two lists) force the tiebreak to determine order.
    @Test
    func fusionBreaksTiesByContentNotUUID() {
        // rrf(X) = 1/61 + 1/62; rrf(Y) = 1/62 + 1/61 — same sum; scores tie.
        let lists1: [(lane: String, items: [(id: String, score: Float)])] = [
            (lane: "bm25", items: [(id: "aaa-alpha", score: 0.5), (id: "bbb-beta", score: 0.5)]),
            (lane: "hamming", items: [(id: "bbb-beta", score: 0.5), (id: "aaa-alpha", score: 0.5)]),
        ]
        let lists2: [(lane: String, items: [(id: String, score: Float)])] = [
            (lane: "bm25", items: [(id: "zzz-alpha", score: 0.5), (id: "aaa-beta", score: 0.5)]),
            (lane: "hamming", items: [(id: "aaa-beta", score: 0.5), (id: "zzz-alpha", score: 0.5)]),
        ]
        let keyMap1: [String: String] = ["aaa-alpha": "Alpha content", "bbb-beta": "Beta content"]
        let keyMap2: [String: String] = ["zzz-alpha": "Alpha content", "aaa-beta": "Beta content"]

        let r1 = GeniusLocusKit.fuseLaneLists(lists1, formula: .rrf, parameters: [:], laneWeight: Self.neutral, query: "", scoring: .rrf,
                                              limit: 2, contentKeyMap: keyMap1)
        let r2 = GeniusLocusKit.fuseLaneLists(lists2, formula: .rrf, parameters: [:], laneWeight: Self.neutral, query: "", scoring: .rrf,
                                              limit: 2, contentKeyMap: keyMap2)

        #expect(r1.count == 2, "run 1 must return 2 results")
        #expect(r2.count == 2, "run 2 must return 2 results")
        #expect(keyMap1[r1[0].id] == "Alpha content", "run 1 rank-0 must be Alpha content, got \(r1[0].id)")
        #expect(keyMap1[r1[1].id] == "Beta content", "run 1 rank-1 must be Beta content, got \(r1[1].id)")
        #expect(keyMap2[r2[0].id] == "Alpha content", "run 2 rank-0 must be Alpha content, got \(r2[0].id)")
        #expect(keyMap2[r2[1].id] == "Beta content", "run 2 rank-1 must be Beta content, got \(r2[1].id)")
        // The fused score is the reciprocal-rank sum, Double-accumulated.
        #expect(abs(r1[0].score - Float(1.0 / 61 + 1.0 / 62)) < 1e-7)
    }

    /// The default empty contentKeyMap falls back to id-string ordering on a tie.
    @Test
    func fusionWithEmptyContentMapFallsBackToIDOrdering() {
        let lists: [(lane: String, items: [(id: String, score: Float)])] = [
            (lane: "bm25", items: [(id: "zzz", score: 0.5), (id: "aaa", score: 0.5)]),
            (lane: "hamming", items: [(id: "aaa", score: 0.5), (id: "zzz", score: 0.5)]),
        ]
        let r = GeniusLocusKit.fuseLaneLists(lists, formula: .rrf, parameters: [:], laneWeight: Self.neutral, query: "", scoring: .rrf, limit: 2)
        #expect(r.count == 2)
        #expect(r[0].id == "aaa", "id fallback: aaa < zzz so aaa must rank first on a tie")
        #expect(r[1].id == "zzz")
    }

    /// A lane at weight 0 votes for nothing: an id only that lane listed is
    /// not returned; a negative weight demotes the lane's high-ranked ids.
    @Test
    func zeroWeightLaneVotesForNothingAndNegativeWeightDemotes() {
        let lists: [(lane: String, items: [(id: String, score: Float)])] = [
            (lane: "bm25", items: [(id: "only-bm25", score: 0.9), (id: "both", score: 0.5)]),
            (lane: "hamming", items: [(id: "both", score: 0.5), (id: "only-hamming", score: 0.4)]),
        ]
        let bm25Off = GeniusLocusKit.fuseLaneLists(lists, formula: .rrf, parameters: [:], laneWeight: { $0 == "bm25" ? 0 : 1 },
                                                   query: "", scoring: .rrf, limit: 10)
        #expect(bm25Off.map(\.id) == ["both", "only-hamming"])
        let bm25Demoted = GeniusLocusKit.fuseLaneLists(lists, formula: .rrf, parameters: [:], laneWeight: { $0 == "bm25" ? -1 : 1 },
                                                       query: "", scoring: .rrf, limit: 10)
        #expect(bm25Demoted.first?.id == "only-hamming", "the lane the bm25 lane liked most is demoted")
        #expect(bm25Demoted.last?.id == "only-bm25")
    }

    #if MOOTX01_DEVELOPER
    /// The `raw` formula on the lane lists is the ordered list merge: the
    /// lists in priority order, each in its own order, dedup by id, every
    /// row's score the score of the list it entered from; a lane's weight
    /// does not reorder it (no rank math). Every row still reaches the log.
    @Test
    func rawFormulaIsTheOrderedListMergeWithEnteringScores() throws {
        let lists: [(lane: String, items: [(id: String, score: Float)])] = [
            (lane: "bm25", items: [(id: "a", score: 0.9), (id: "b", score: 0.5)]),
            (lane: "hamming", items: [(id: "b", score: 0.7), (id: "c", score: 0.4)]),
        ]
        let path = TestScratch.directory
            .appendingPathComponent("fuse-raw-\(UUID().uuidString).jsonl").path
        let r = GeniusLocusKit.fuseLaneLists(lists, formula: .raw, parameters: [:], laneWeight: Self.neutral,
                                             query: "q", scoring: .raw, limit: 10, logPath: path)
        #expect(r.map(\.id) == ["a", "b", "c"], "the bm25 list, then the vector list, dedup by id")
        #expect(r.map(\.score) == [0.9, 0.5, 0.4], "each row's score is the score of the list it entered from")
        let cut = GeniusLocusKit.fuseLaneLists(lists, formula: .raw, parameters: [:], laneWeight: Self.neutral,
                                               query: "q", scoring: .raw, limit: 2)
        #expect(cut.map(\.id) == ["a", "b"])
        let lines = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").map(String.init).filter { !$0.hasPrefix("{\"kind\":") }
        #expect(lines.count == 3, "every row is logged")
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            #expect(object["formula"] as? String == "raw")
            if object["id"] as? String == "b" {
                #expect((object["final"] as? Double).map { abs($0 - 0.5) < 1e-6 } == true, "b entered from the bm25 list")
                #expect((object["vector"] as? Double).map { abs($0 - 0.7) < 1e-6 } == true, "b's hamming column is still its lane score")
            }
        }
    }
    #endif
}
