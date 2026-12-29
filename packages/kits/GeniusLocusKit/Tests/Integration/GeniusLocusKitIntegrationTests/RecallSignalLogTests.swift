// RecallSignalLogTests.swift
// The recall signal log writes one line per scored candidate when a path is configured.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
@testable import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// The recall signal log: with a path configured, a union-best matrix-aware
/// recall appends one JSON line per scored candidate, the indexed drawer
/// among them with its selected rank and its per-provider dense cosine; with
/// no path configured nothing is written. Twin of Rust
/// `signal_log_writes_one_line_per_scored_candidate`.
@Suite("Recall signal log", .scratchDirectory)
struct RecallSignalLogTests {
    #if MOOTX01_DEVELOPER
    @Test("a configured log receives one line per scored candidate; an unconfigured estate writes nothing")
    func logsEveryScoredCandidate() async throws {
        let (kit, handle, drawer) = try await openEstateWithFloatCorpusAndIngest()
        let path = TestScratch.directory
            .appendingPathComponent("signal-log-\(UUID().uuidString).jsonl").path
        let request = GLKRecallRequest(
            frame: recallAllActive(), mode: .unionBest, scoring: .matrixAware, limit: 5,
            fallback: .failClosed, queryText: "dense float lane test", origin: .internal)

        _ = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(!FileManager.default.fileExists(atPath: path), "nothing is written before a path is configured")

        await kit.configureSignalLog(path, for: handle)
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.hits.contains { $0.id == drawer.id })
        let text = try String(contentsOfFile: path, encoding: .utf8)
        let lines = text.split(separator: "\n").map(String.init).filter { !$0.hasPrefix("{\"kind\":") }
        #expect(!lines.isEmpty)
        var sawDrawer = false
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            for key in ["query", "id", "selectedRank", "formula", "final", "raw", "locus", "bm25", "vector", "dense",
                        "span", "cross", "fieldFit", "coOccurrence", "temporal", "graph", "preference",
                        "sources", "ranks", "denseSignals"] {
                #expect(object[key] != nil, "line lacks \(key): \(line)")
            }
            #expect(object["query"] as? String == "dense float lane test")
            #expect(object["formula"] as? String == "weighted", "matrixAware with no Shape formula ranks by `weighted`")
            #expect(object["cross"] is NSNull, "no directive, formula or stage scored the cross column: null, never 0")
            let ranks = try #require(object["ranks"] as? [String: Any])
            #expect(!ranks.isEmpty, "every logged row was listed by at least one lane")
            if object["id"] as? String == drawer.id {
                sawDrawer = true
                #expect((object["selectedRank"] as? Int ?? 0) >= 1, "the returned drawer carries its rank")
                let signals = object["denseSignals"] as? [String: Any] ?? [:]
                #expect(!signals.isEmpty, "the indexed drawer carries its per-provider dense cosine")
            }
        }
        #expect(sawDrawer, "the indexed drawer is among the logged candidates")

        await kit.configureSignalLog(nil, for: handle)
        _ = try await kit.recall(handle, request, now: testSupportEstateInstant)
        let after = try String(contentsOfFile: path, encoding: .utf8)
        #expect(after == text, "clearing the path stops the log")
    }

    /// A Shape naming `rrf` on the union-best lane fuses every lane the rows
    /// carry a rank for: every logged row some lane ranked scores above 0
    /// under the `rrf` formula (an empty lane list would score every row 0
    /// and leave the order to the selector). Twin of Rust
    /// `rrf_formula_on_union_best_fuses_every_ranked_lane`.
    @Test("a Shape formula of rrf on unionBest scores every ranked row through the lane ranks")
    func rrfFormulaFusesEveryRankedLane() async throws {
        let (kit, handle, drawer) = try await openEstateWithFloatCorpusAndIngest()
        let path = TestScratch.directory
            .appendingPathComponent("signal-log-rrf-\(UUID().uuidString).jsonl").path
        await kit.configureSignalLog(path, for: handle)
        let request = GLKRecallRequest(
            frame: recallAllActive(), mode: .unionBest, scoring: .matrixAware, limit: 5,
            fallback: .failClosed, queryText: "dense float lane test", origin: .internal,
            recallShape: RecallShape(formula: "rrf"))
        let result = try await kit.recall(handle, request, now: testSupportEstateInstant)
        #expect(result.hits.contains { $0.id == drawer.id })
        let exists = FileManager.default.fileExists(atPath: path)
        try #require(exists, "the Ranker logs every scored recall; hits=\(result.hits.count) degraded=\(result.degradedStages) mode=\(result.plan.effectiveMode)")
        let text = try #require(try? String(contentsOfFile: path, encoding: .utf8), "log unreadable at \(path)")
        let lines = text.split(separator: "\n").map(String.init).filter { !$0.hasPrefix("{\"kind\":") }
        #expect(!lines.isEmpty)
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            #expect(object["formula"] as? String == "rrf", "the Shape's formula is the one the Ranker applied")
            let ranks = try #require(object["ranks"] as? [String: Any])
            #expect(!ranks.isEmpty, "every logged row was listed by at least one lane")
            #expect((object["final"] as? Double ?? 0) > 0, "a ranked row scores under rrf: \(line)")
        }
    }
    #endif
}
