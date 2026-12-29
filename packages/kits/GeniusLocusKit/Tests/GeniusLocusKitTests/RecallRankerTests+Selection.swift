// RecallRankerTests+Selection.swift
//
// RecallRankerTests: parameter precedence, per-technique masks and the selector with
// its log line (suite declared in RecallRankerTests.swift).

import Foundation
import Testing
@testable import GeniusLocusKit

extension RecallRankerTests {

    @Test("parameters resolve defaults, then the manifest, then the Shape")
    func parameterPrecedence() {
        let table = RecallRanker.parameters(for: .rankConsensus, manifest: ["k": 10, "bonusTop5": 0.5],
                                            shape: ["bonusTop5": 0.9])
        #expect(table["k"] == 10)
        #expect(table["bonusTop5"] == 0.9)
        #expect(table["bonusTop10"] == 0.02, "an untouched key keeps the formula default")
        #expect(RecallShape(formula: "logBlend").resolvedFormula == .logBlend)
        #expect(RecallShape(formula: "no-such-formula").resolvedFormula == nil, "an unknown name degrades to nil")
    }

    @Test("every technique ranks the rows in its proposal set; a row outside it ranks 0 and keeps its score")
    func everyFormulaScoresMasksEachTechniquesRows() {
        let rows = Self.rows()
        let unmasked = RecallTechnique(formula: .lexical, parameters: [:], proposeFrom: nil, needs: .empty)
        // The fixture ranks a, c and d in the bm25 lane and b and c in the
        // Hamming and dense lanes; a technique proposing from bm25 alone holds
        // a, c and d, and b is outside it.
        let bm25Only = RecallTechnique(formula: .lexical, parameters: [:], proposeFrom: ["bm25": 10], needs: .empty)
        let every = RecallRanker.everyFormulaScores(rows: rows, context: Self.context(.lexical),
                                                    techniques: [unmasked, bm25Only])
        #expect(every.count == 2)
        #expect(every[0].scores == every[1].scores, "the mask never changes a score")
        let members = (0..<rows.count).filter { bm25Only.proposes($0, in: rows) }
        for i in 0..<rows.count where !members.contains(i) {
            #expect(every[1].ranks[i] == 0, "\(rows.ids[i]) is outside the bm25 set: rank 0")
        }
        #expect(members.map { every[1].ranks[$0] }.sorted() == Array(1...members.count),
                "the set's rows rank 1…n among themselves")
        #expect(members.map { rows.ids[$0] } == ["a", "c", "d"])
        #expect(every[0].ranks.allSatisfy { $0 > 0 }, "no mask: every row ranks")
    }

    #if MOOTX01_DEVELOPER
    @Test("rank applies the selector, numbers the returned rows and logs every row with its rank")
    func rankSelectsAndLogs() throws {
        let rows = Self.rows()
        let path = TestScratch.directory
            .appendingPathComponent("ranker-\(UUID().uuidString).jsonl").path
        let (scores, ranked) = RecallRanker.rank(
            rows: rows, context: Self.context(.lexical, logPath: path),
            techniques: RecallTechnique.everyFormula(manifest: [:], shape: [:])) { scores in
            Array((0..<rows.count).sorted { scores[$0] > scores[$1] }.prefix(2))
        }
        #expect(scores.count == 4)
        #expect(ranked.map(\.id) == ["a", "c"])
        #expect(ranked.map(\.rank) == [1, 2])
        let all = try String(contentsOfFile: path, encoding: .utf8).split(separator: "\n").map(String.init)
        let header = try #require(try JSONSerialization.jsonObject(with: Data(all[0].utf8)) as? [String: Any])
        #expect(header["kind"] as? String == "query" && header["runId"] as? String == "run-7", "the query header leads")
        #expect(header["formula"] as? String == "lexical" && header["scoring"] as? String == "matrixAware")
        #expect(header["pool"] as? Int == 4 && header["budget"] is NSNull, "no budget on this path reads null")
        #expect((header["laneWeights"] as? [String: Double])?["bm25"] == 1.0)
        let lines = all.filter { !$0.hasPrefix("{\"kind\":") }
        #expect(lines.count == 4, "every row is logged, returned or not")
        var byID: [String: [String: Any]] = [:]
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            byID[object["id"] as! String] = object
        }
        #expect(byID["a"]?["selectedRank"] as? Int == 1)
        #expect(byID["b"]?["selectedRank"] as? Int == 0)
        #expect(byID["a"]?["formula"] as? String == "lexical")
        #expect((byID["c"]?["final"] as? Double).map { abs($0 - 0.5) < 1e-6 } == true, "final is the formula's score (lexical: bm25)")
        #expect((byID["b"]?["raw"] as? Double).map { abs($0 - 1.0) < 1e-6 } == true, "raw is the row's lane-max relevance, not the formula's score")
        #expect((byID["b"]?["final"] as? Double).map { abs($0 - 0.0) < 1e-6 } == true, "b has no bm25: lexical scores it 0 while raw stays 1")
        #expect(byID["a"]?["span"] is NSNull, "a has no span row: null, not 0")
        #expect((byID["b"]?["span"] as? Double).map { abs($0 - 0.9) < 1e-6 } == true)
        #expect(byID["b"]?["cross"] is NSNull)
        #expect((byID["c"]?["ranks"] as? [String: Int]) == ["bm25": 2, "hamming": 2, "dense": 2, "span": 2])
    }
    #endif
}
