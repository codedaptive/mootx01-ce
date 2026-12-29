// RecallPlanEquivalenceTests+SharedPool.swift
// RecallPlanEquivalenceTests: served-versus-cold equivalence, technique ranks and read counts (suite declared in RecallPlanEquivalenceTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallPlanEquivalenceTests {
    // slow: the complete fixture/formula/scoring/hydration/log product, including the shared MMR vector, is the equivalence proof.
    @Test("every fixture × formula × scoring × hydration × log: a call served from the shared pool returns what a cold call returns")
    func servedCallEqualsTheColdCall() async throws {
        try await withIntellectusLock(exclusive: false) {
            for fixture in [try await fourDrawer(), try await mmr(), try await crossStage()] {
                for scoring in [GLKRecallScoring.matrixAware, .raw] {
                    for hydration in [HydrationLevel.full, .structured] {
                        for formula in RecallFormula.allCases {
                            for log in [false, true] {
                                let label = "\(fixture.name) \(scoring) \(hydration) \(formula.rawValue) log=\(log)"
                                try await compare(fixture, request(fixture, scoring: scoring, hydration: hydration,
                                                                   formula: formula), log: log, label: label)
                            }
                        }
                    }
                }
            }
        }
    }

    #if MOOTX01_DEVELOPER
    @Test("two techniques on one call: each technique's logged rank is its own call's, ratings included")
    func everyTechniqueRanksAsItsOwnCall() async throws {
        try await withIntellectusLock(exclusive: false) {
            let fixture = try await fourDrawer()
            // A tournament rating on one drawer: the `weighted` formula reads it.
            let estate = try await fixture.kit.estate(for: fixture.handle)
            let probe = try await fixture.kit.recall(fixture.handle, request(fixture, scoring: .raw, hydration: .structured, formula: .raw), now: Self.t0.addingTimeInterval(1_000))
            let rated = try #require(probe.hits.last?.id)
            try await estate.upsertRecallRatings([RecallRating(drawerID: rated, rating: 5, contests: 1, updatedAt: Self.t0)])
            func ranks(selecting formula: RecallFormula) async throws -> [String: [String: Int]] {
                let path = logPath("technique-\(formula.rawValue)")
                await fixture.kit.configureSignalLog(path, runID: "eq", for: fixture.handle)
                _ = try await fixture.kit.recall(fixture.handle, request(fixture, scoring: .raw, hydration: .structured, formula: formula), now: Self.t0.addingTimeInterval(1_000))
                await fixture.kit.configureSignalLog(nil, for: fixture.handle)
                var byID: [String: [String: Int]] = [:]
                for line in try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n") where !line.hasPrefix("{\"kind\":") {
                    let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
                    byID[object["id"] as! String] = object["formulaRanks"] as? [String: Int]
                }
                try? FileManager.default.removeItem(atPath: path)
                return byID
            }
            let underRaw = try await ranks(selecting: .raw)
            for formula in RecallFormula.allCases {
                let own = try await ranks(selecting: formula)
                for (id, ranks) in own {
                    #expect(underRaw[id]?[formula.rawValue] == ranks[formula.rawValue],
                            "\(formula.rawValue) ranks \(id) as its own call does")
                }
            }
        }
    }
    #endif

    @Test("read counts: one body read at most, batched engrams and payloads, no per-id read; the cache serves a second call")
    func readCountsAndTheSharedPool() async throws {
        try await withIntellectusLock(exclusive: false) {
            let fixture = try await fourDrawer()
            let kit = fixture.kit, handle = fixture.handle
            let structured = request(fixture, scoring: .raw, hydration: .structured, formula: .raw, door: "memory_search")
            let cold = try #require(try await compare(fixture, structured, log: false, label: "read counts").cold)
            print("RECALL_PLAN_READS structured raw cold=\(cold)")
            #expect(cold.bodyReads <= 1, "one body read per question (the returned rows)")
            #expect(cold.poolLoads == 1 && cold.engramBatchReads <= 1)
            #expect(cold.denseFillSignalBatches == cold.denseFillCalls, "one payload batch per dense signal")
            #expect(cold.perIDVectorReads == 0 && cold.perIDPayloadReads == 0)
            #expect(cold.frameScans == 0, "a question scans no frame")
            // The routed second call: same question, another door, within the
            // window. It reads no lane and no pool, and returns a cold call's order.
            let shaped = request(fixture, scoring: .raw, hydration: .structured, formula: .raw, door: "recall_shaped")
            let warmResult = try await kit.recall(handle, shaped, now: Self.t0.addingTimeInterval(1_000))
            let warm = try #require(await kit.lastRecallReadCounts[handle])
            #expect(warm.poolLoads == 0 && warm.lexicalReads == 0 && warm.denseNearestReads == 0,
                    "the second call reads no lane and no pool (got \(warm))")
            await kit.bumpRecallGeneration(handle)
            let coldResult = try await kit.recall(handle, shaped, now: Self.t0.addingTimeInterval(1_000))
            #expect(warmResult.hits.map(\.id) == coldResult.hits.map(\.id), "the shared pool returns a cold call's order")
            #expect(warmResult.hits.map(\.explanation) == coldResult.hits.map(\.explanation))
            // A capture between two calls invalidates the shared pool.
            _ = try await kit.capture(handle, frame("doc4 queryword omega", room: "eq-room"), now: Self.t0.addingTimeInterval(5))
            _ = try await kit.recall(handle, shaped, now: Self.t0.addingTimeInterval(1_000))
            let afterCapture = try #require(await kit.lastRecallReadCounts[handle])
            #expect(afterCapture.poolLoads == 1, "a write between two calls makes the next one read")
        }
    }
}
