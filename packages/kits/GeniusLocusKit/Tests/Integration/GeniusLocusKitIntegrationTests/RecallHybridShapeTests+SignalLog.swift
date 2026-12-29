// RecallHybridShapeTests+SignalLog.swift
// RecallHybridShapeTests: the hybrid `.raw` signal-log rows, door-prefixed files and per-formula scores (suite declared in RecallHybridShapeTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallHybridShapeTests {
    /// Hybrid `.raw` goes through the Ranker like every scored recall: with a
    /// signal log configured every candidate is logged under the `raw`
    /// formula, the returned rows carry their final rank and `final` is the
    /// entering lane's score. Twin of Rust `hybrid_raw_logs_every_row_under_the_raw_formula`.
    #if MOOTX01_DEVELOPER
    @Test("hybrid .raw logs every row under the raw formula with its final rank")
    func hybridRawLogsEveryRowUnderTheRawFormula() async throws {
        let (kit, handle, ids, query, oracle) = try await openFourDrawerEstate()
        let path = TestScratch.directory
            .appendingPathComponent("signal-log-hybrid-raw-\(UUID().uuidString).jsonl").path
        await kit.configureSignalLog(path, for: handle)
        let result = try await kit.recall(handle, request(mode: .hybrid, scoring: .raw, limit: 10, query: query), now: Self.t0.addingTimeInterval(10))
        #expect(result.hits.map(\.id) == [ids[0], ids[1], ids[2]])
        let lines = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").map(String.init).filter { !$0.hasPrefix("{\"kind\":") }
        #expect(lines.count == 3, "the three candidates the lanes listed are logged (got \(lines.count))")
        var ranks: [String: Int] = [:]
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            #expect(object["formula"] as? String == "raw")
            let id = try #require(object["id"] as? String)
            ranks[id] = object["selectedRank"] as? Int
            let entering = oracle.bm25[id] ?? oracle.vector[id] ?? 0
            #expect((object["final"] as? Double).map { abs($0 - Double(entering)) < 1e-6 } == true,
                    "\(id): the logged final is the entering lane's score")
        }
        #expect(ranks[ids[0]] == 1 && ranks[ids[1]] == 2 && ranks[ids[2]] == 3, "final ranks follow the merge order")
    }

    /// Twin of Rust `a_request_naming_a_door_logs_to_the_door_prefixed_file`.
    @Test("a request naming a door logs to the door-prefixed sibling file; memory_search and no door log to the configured file")
    func aRequestNamingADoorLogsToTheDoorPrefixedFile() async throws {
        let (kit, handle, _, query, _) = try await openFourDrawerEstate()
        let dir = TestScratch.directory.appendingPathComponent("signal-log-door-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("signal-log-run1.jsonl").path
        await kit.configureSignalLog(path, for: handle)
        let base = request(mode: .hybrid, scoring: .raw, limit: 10, query: query)
        for door in [nil, "memory_search", "recall_precise"] as [String?] {
            let named = GLKRecallRequest(
                frame: base.frame, mode: base.mode, scoring: base.scoring, limit: base.limit,
                fallback: base.fallback, queryText: base.queryText, origin: base.origin, door: door)
            _ = try await kit.recall(handle, named, now: Self.t0.addingTimeInterval(10))
        }
        let doorPath = dir.appendingPathComponent("recall_precise-signal-log-run1.jsonl").path
        #expect(RecallSignalLog.doorPath(path, door: "recall_precise") == doorPath)
        #expect(RecallSignalLog.doorPath(path, door: "memory_search") == path)
        #expect(RecallSignalLog.doorPath(path, door: nil) == path)
        let configured = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").filter { $0.hasPrefix("{\"kind\":") }
        let prefixed = try String(contentsOfFile: doorPath, encoding: .utf8).split(separator: "\n").filter { $0.hasPrefix("{\"kind\":") }
        #expect(configured.count == 2, "the no-door and memory_search recalls write the configured file (got \(configured.count) headers)")
        #expect(prefixed.count == 1, "the recall_precise recall writes its own file (got \(prefixed.count) headers)")
    }

    /// Twin of Rust `a_logged_row_carries_every_formulas_score_and_rank`.
    @Test("a logged row carries every formula's score and rank; the selected formula's rank is the returned rank (ADR-034)")
    func aLoggedRowCarriesEveryFormulasScoreAndRank() async throws {
        let (kit, handle, ids, query, _) = try await openFourDrawerEstate()
        let path = TestScratch.directory
            .appendingPathComponent("signal-log-every-formula-\(UUID().uuidString)").appendingPathComponent("log.jsonl").path
        try FileManager.default.createDirectory(atPath: (path as NSString).deletingLastPathComponent, withIntermediateDirectories: true)
        await kit.configureSignalLog(path, for: handle)
        let result = try await kit.recall(handle, request(mode: .hybrid, scoring: .raw, limit: 10, query: query), now: Self.t0.addingTimeInterval(10))
        #expect(result.hits.map(\.id) == [ids[0], ids[1], ids[2]])
        let text = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").map(String.init)
        let headerLine = try #require(text.first)
        let header = try #require(try JSONSerialization.jsonObject(with: Data(headerLine.utf8)) as? [String: Any])
        #expect(header["formulas"] as? [String] == RecallFormula.allCases.map(\.rawValue))
        for line in text.dropFirst() {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            let scores = try #require(object["formulaScores"] as? [String: Double])
            let ranks = try #require(object["formulaRanks"] as? [String: Int])
            #expect(Set(scores.keys) == Set(RecallFormula.allCases.map(\.rawValue)))
            #expect(Set(ranks.keys) == Set(RecallFormula.allCases.map(\.rawValue)))
            // The hybrid .raw selection is the raw score order, so the raw
            // formula's own rank is the returned rank on every returned row.
            if let selected = object["selectedRank"] as? Int, selected > 0 {
                #expect(ranks["raw"] == selected, "\(object["id"] ?? ""): raw rank \(ranks["raw"] ?? -1) vs selected \(selected)")
            }
            #expect((scores["raw"].map { abs($0 - (object["final"] as? Double ?? -1)) < 1e-6 }) == true,
                    "the raw formula's logged score is the row's final under the raw formula")
        }
    }
    #endif
}
