import Testing
import Foundation
@testable import CorpusKit
import CorpusKitTestSupport
@Suite("BM25Weighting — SPARSE-3 quantization conformance", .scratchDirectory)
struct BM25WeightingTests {
    @Test("SPARSE-3 BM25 quantized impacts + correct top-2")
    func sparse3BM25Quantization() {
        let params = BM25Parameters(k1: 1.2, b: 0.75)
        let termFreqs: BM25Weighting.TermFreqTable = [
            "cat":  ["doc1": 2, "doc2": 1],
            "dog":  ["doc1": 1, "doc3": 3],
            "bird": ["doc2": 1, "doc3": 1]
        ]
        let docLengths: [String: Int] = ["doc1": 3, "doc2": 2, "doc3": 4]
        let (index, termMapping) = BM25Weighting.build(termFreqs: termFreqs, docLengths: docLengths, parameters: params)
        guard let catID = termMapping["cat"], let dogID = termMapping["dog"] else {
            Issue.record("term mapping must contain 'cat' and 'dog'")
            return
        }
        let query = [(termID: catID, queryWeight: invertedIndexQuantScale), (termID: dogID, queryWeight: invertedIndexQuantScale)]
        let all3 = index.exhaustiveScan(query: query, k: 3)
        let byID = Dictionary(uniqueKeysWithValues: all3.map { ($0.itemID, $0.impact) })
        let doc1Score = byID["doc1"] ?? 0
        let doc2Score = byID["doc2"] ?? 0
        let doc3Score = byID["doc3"] ?? 0
        #expect(doc1Score > doc3Score,
                "doc1 (cat+dog) must score higher than doc3 (dog only)")
        #expect(doc1Score > doc2Score,
                "doc1 (cat+dog) must score higher than doc2 (cat only)")
        #expect(doc3Score > doc2Score,
                "doc3 (dog×3) should score higher than doc2 (cat×1)")
        let topK2WAND = index.topK(query: query, k: 2, algorithm: .wand)
        let topK2BMW  = index.topK(query: query, k: 2, algorithm: .blockMaxWand)
        let topK2Scan = index.exhaustiveScan(query: query, k: 2)
        #expect(topK2WAND.count == 2)
        #expect(topK2WAND[0].itemID == "doc1",
                "top-1 must be doc1 (cat+dog combined), got \(topK2WAND[0].itemID)")
        #expect(topK2WAND.map(\.itemID) == topK2BMW.map(\.itemID),
                "WAND and BMW must agree")
        #expect(topK2WAND.map(\.itemID) == topK2Scan.map(\.itemID),
                "WAND and exhaustive must agree")
    }
    @Test("Quantization round-half-even matches pinned values")
    func quantizationRoundHalfEven() {
        #expect(quantizeImpact(0.0) == 0)
        #expect(quantizeImpact(1.0) == 100)
        #expect(quantizeImpact(0.005) == 0,    "0.5 rounds to even 0")
        #expect(quantizeImpact(0.015) == 2,    "1.5 rounds to even 2")
        #expect(quantizeImpact(0.025) == 2,    "2.5 rounds to even 2")
        #expect(quantizeImpact(0.035) == 4,    "3.5 rounds to even 4")
        #expect(quantizeImpact(0.645) == 64,   "64.5 rounds to even 64")
        #expect(quantizeImpact(-0.005) == 0,   "-0.5 rounds to even 0")
    }
    @Test(arguments: [(Double.nan, Int32.zero), (.infinity, Int32.max), (-.infinity, Int32.min)])
    func quantizeNonFiniteImpact(value: Double, expected: Int32) {
        #expect(quantizeImpact(value) == expected)
    }
    @Test(arguments: [(Double.nan, 0.75, 1.0), (1.5, .nan, 1.0), (1.5, 0.75, .nan)])
    func impactWithNaNInputs(k1: Double, b: Double, averageDocLength: Double) {
        #expect(BM25Weighting.impact(termFrequency: 1, docLength: 1, idf: 1, averageDocLength: averageDocLength, parameters: .init(k1: k1, b: b)) == 0)
    }
    @Test("BM25 build with empty corpus returns empty index")
    func emptyCorpusEmpty() {
        let (index, _) = BM25Weighting.build(termFreqs: [:], docLengths: [:])
        let hits = index.topK(query: InvertedIndexConformanceTests.bm25Query([0]), k: 5)
        #expect(hits.isEmpty)
    }

    @Test(arguments: [
        ("x", Optional<[String]>.none, false), ("x", [], false), ("x", ["absent"], false),
        ("x", ["other"], false), ("x", ["a"], false), ("x", ["a", "a"], false), ("x", ["a", "c", "other"], false),
        ("y", nil, false), ("y", [], false), ("y", ["other", "a"], false), ("X", nil, false), ("X", [], true), ("X", ["a"], false)
    ])
    func rejectsUnverifiablePrior(item: String, prior: [String]?, expected: Bool) {
        var resident = BM25ResidentIndex(termFreqs: ["a": ["x": 1], "c": ["x": 1]], docLengths: ["x": 2])
        let setup = resident.apply(.init(itemID: "y", termFrequencies: ["other": 1], length: 1, priorTerms: []))
        #expect(setup)
        let applied = resident.apply(.init(itemID: item, termFrequencies: ["b": 1], length: 1, priorTerms: prior))
        #expect(applied == expected)
        #expect(resident.documentCount == (expected ? 3 : 2))
        #expect(resident.tombstoneCount == 0)
        #expect(resident.documentFrequency(of: "other") == 1)
        #expect(resident.documentFrequency(of: "b") == (expected ? 1 : 0))
        if item == "X", prior == ["a"] {
            let first = resident.apply(.init(itemID: "X", termFrequencies: ["a": 1], length: 1, priorTerms: []))
            #expect(first)
            #expect(resident.documentFrequency(of: "a") == 2)
        }
    }

    @Test(arguments: [
        ("overlay", ["common", "rare"], ["doc199"]),
        ("overlay", ["common"], []),
        ("wand", ["common", "rare"], ["doc199"]),
        ("wand", ["common"], []),
        ("blockMaxWand", ["common", "rare"], ["doc199"]),
        ("blockMaxWand", ["common"], []),
        ("exhaustiveScan", ["common", "rare"], ["doc199"]),
        ("exhaustiveScan", ["common"], []),
        ("scopedTopK", ["common", "rare"], ["doc199"]),
        ("scopedTopK", ["common"], [])
    ])
    func residentRankingDropsZeroImpact(path: String, terms: [String], expected: [String]) {
        var table = BM25Weighting.TermFreqTable()
        var lengths = [String: Int]()
        for i in 0..<200 {
            let id = String(format: "doc%03d", i)
            table["common", default: [:]][id] = 1
            lengths[id] = i == 199 ? 2 : 1
        }
        table["rare"] = ["doc199": 1]
        var resident = BM25ResidentIndex(
            termFreqs: path == "overlay" ? [:] : table,
            docLengths: path == "overlay" ? [:] : lengths
        )
        if path == "overlay" {
            for i in 0..<200 {
                let id = String(format: "doc%03d", i)
                let frequencies = i == 199 ? ["common": 1, "rare": 1] : ["common": 1]
                let applied = resident.apply(.init(itemID: id, termFrequencies: frequencies,
                                                   length: i == 199 ? 2 : 1, priorTerms: []))
                #expect(applied)
            }
        }
        let hits: [SparseHit]
        switch path {
        case "overlay", "wand":
            hits = resident.topK(queryTerms: terms, k: 250, algorithm: .wand)
        case "blockMaxWand":
            hits = resident.topK(queryTerms: terms, k: 250, algorithm: .blockMaxWand)
        case "exhaustiveScan":
            hits = resident.exhaustiveScan(queryTerms: terms, k: 250)
        default:
            hits = resident.topK(queryTerms: terms, k: 250) { $0 != "doc198" }
        }
        #expect(hits.map(\.itemID) == expected)
    }

    @Test(arguments: [BM25Parameters(), BM25Parameters(k1: 1.2), BM25Parameters(b: 1.5)])
    func rankingEquivalence(parameters: BM25Parameters) {
        var seed: UInt64 = 0xB025
        func draw(_ limit: UInt64) -> Int {
            seed = seed &* 6364136223846793005 &+ 1
            return Int((seed >> 32) % limit)
        }
        var table = BM25Weighting.TermFreqTable()
        var lengths = [String: Int]()
        for i in 0..<300 {
            let id = "d\(i)"
            lengths[id] = 5 + draw(400)
            table["common", default: [:]][id] = 1 + draw(5)
            for t in 1...40 where draw(UInt64(t)) == 0 { table["t\(t)", default: [:]][id] = 1 + draw(20) }
        }
        table["retired"] = ["d128": 2]
        table["orphan"] = ["noLength": 1]
        lengths["noTerms"] = 42
        var resident = BM25ResidentIndex(termFreqs: table, docLengths: lengths)
        let changes: [(String, [String: Int])] = [
            ("new0", ["overlay": 1, "common": 1]), ("d64", ["overlay": 2, "t1": 1]),
            ("new0", ["overlay": 7]), ("d128", [:]), ("new0", [:]), ("d64", [:]),
            ("missing", [:]), ("noLength", [:]), ("noTerms", ["overlay": 2]), ("d64", ["common": 1])
        ]
        let queries = [["common"], ["overlay"], ["retired"], ["orphan"], ["t1", "common"],
                       ["t2", "t13", "overlay"], ["common", "common", "t4", "retired"], ["t7", "t9", "t12", "t40"]]
        var mismatches = 0
        func admitted(_ item: String) -> Bool { item.utf8.last.map { byte in byte % 2 == 0 } ?? false }
        for (item, tf) in changes {
            let prior = table.keys.filter { term in table[term]?[item] != nil }
            let length = tf.values.reduce(0, +)
            let applied = resident.apply(.init(itemID: item, termFrequencies: tf, length: length, priorTerms: prior))
            #expect(applied)
            for term in prior { table[term]?[item] = nil }
            for (term, frequency) in tf { table[term, default: [:]][item] = frequency }
            lengths[item] = tf.isEmpty ? nil : length
            #expect(resident.documentCount == lengths.count)
            #expect(resident.totalLength == lengths.values.reduce(0, +))
            for (term, posts) in table { #expect(resident.documentFrequency(of: term) == posts.count) }
            let fresh = BM25Weighting.build(termFreqs: table, docLengths: lengths, parameters: parameters)
            for terms in queries {
                let pairs = BM25Weighting.queryPairs(queryTerms: terms, termMapping: fresh.termMapping)
                for k in [1, 5, 10, lengths.count + 10] {
                    let expected = fresh.index.exhaustiveScan(query: pairs, k: k)
                    let allowed = fresh.index.scopedTopK(query: pairs, k: k, isAllowed: admitted)
                    let wand = resident.topK(queryTerms: terms, k: k, parameters: parameters, algorithm: .wand)
                    let bmw = resident.topK(queryTerms: terms, k: k, parameters: parameters, algorithm: .blockMaxWand)
                    let scan = resident.exhaustiveScan(queryTerms: terms, k: k, parameters: parameters)
                    let scoped = resident.topK(queryTerms: terms, k: k, parameters: parameters, isAllowed: admitted)
                    if wand != expected || bmw != expected || scan != expected || scoped != allowed {
                        mismatches += 1
                        Issue.record("after \(item): \(terms), k=\(k)")
                    }
                }
            }
        }
        #expect(mismatches == 0)
    }
}
