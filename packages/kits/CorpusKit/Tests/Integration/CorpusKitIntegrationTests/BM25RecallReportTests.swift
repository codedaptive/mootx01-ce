import Foundation
import Testing
@testable import CorpusKit

struct BM25RecallReportTests {
    static let reportPath = ProcessInfo.processInfo.environment["CK_BM25_RECALL_REPORT"] ?? ""

    @Test(.enabled(if: !BM25RecallReportTests.reportPath.isEmpty))
    func recallReport() throws {
        let docs = try documents()
        let split = docs.count * 4 / 5
        let edits = split / 20
        var live = Dictionary(uniqueKeysWithValues: (0..<split).map { i in (String(i), docs[i]) })
        let initial = Snapshot(live)
        var resident = BM25ResidentIndex(termFreqs: initial.table, docLengths: initial.lengths)
        func replace(_ index: Int, with tokens: [String]) throws {
            let id = String(index)
            let prior = Set(live[id, default: []]).sorted()
            let tf = Dictionary(grouping: tokens, by: { word in word }).mapValues(\.count)
            let applied = resident.apply(.init(itemID: id, termFrequencies: tf, length: tokens.count, priorTerms: prior))
            try #require(applied)
            live[id] = tokens.isEmpty ? nil : tokens
        }
        for i in split..<docs.count { try replace(i, with: docs[i]) }
        let additions = Snapshot(live.filter { id, _ in initial.lengths[id] == nil })
        for i in 0..<edits { try replace(i, with: docs[split + i]) }
        for i in edits..<(2 * edits) { try replace(i, with: []) }

        let current = Snapshot(live)
        let fresh = BM25Weighting.build(termFreqs: current.table, docLengths: current.lengths)
        let queries = current.queries()
        try #require(queries.count >= 20)
        var exactMatches = 0, tieDifferencesCount = 0, freshMismatches = 0, changed = 0
        var exactOverlap = 0.0, frozenOverlap = 0.0, minimum = 1.0, maxImpactError = 0.0
        for terms in queries {
            let hits = resident.topK(queryTerms: terms, k: 10, algorithm: .blockMaxWand)
            let ids = hits.map(\.itemID)
            let pairs = BM25Weighting.queryPairs(queryTerms: terms, termMapping: fresh.termMapping)
            if hits != fresh.index.exhaustiveScan(query: pairs, k: 10) { freshMismatches += 1 }
            let scores = current.scores(terms)
            let exact = topTen(scores)
            if ids == exact { exactMatches += 1 }
            exactOverlap += overlap(ids, exact)
            tieDifferencesCount += tieDifferences(hits, scores)
            for hit in hits {
                let raw = try #require(scores[hit.itemID])
                maxImpactError = max(maxImpactError, abs(Double(hit.impact) - raw * 100))
            }
            let before = topTen(initial.frozenScores(terms, additions: additions))
            let shared = overlap(before, ids)
            frozenOverlap += shared
            minimum = min(minimum, shared)
            if before != ids { changed += 1 }
        }
        let n = Double(queries.count)
        let report: [String: Any] = [
            "fixturesInOrder": Self.files, "firstNonemptyDocuments": docs.count,
            "initial": split, "added": docs.count - split, "reindexed": edits, "removed": edits,
            "queryCount": queries.count, "queries": queries,
            "freshIntegerTop10Mismatches": freshMismatches,
            "exactF64": ["identicalOrderedTop10Share": Double(exactMatches) / n,
                         "meanTop10Overlap": exactOverlap / n, "tieOrderPairInversions": tieDifferencesCount,
                         "maxAbsoluteImpactError": maxImpactError, "maxAbsoluteBM25Error": maxImpactError / 100],
            "buildSnapshotPlusAdditionsUsingBuildTimeNAndDfAndAvgdlVsLive": [
                "meanTop10Overlap": frozenOverlap / n, "minTop10Overlap": minimum,
                "changedOrderedTop10Share": Double(changed) / n
            ]
        ]
        try JSONSerialization.data(withJSONObject: report, options: [.prettyPrinted, .sortedKeys])
            .write(to: URL(fileURLWithPath: Self.reportPath), options: .atomic)
        #expect(freshMismatches == 0)
    }
}
