import Foundation
import Testing
@testable import CorpusKit

extension BM25RecallReportTests {
    struct Fixture: Decodable {
        struct Document: Decodable {
            let text: String?
            let content: String?
        }
        let cases: [Document]
    }

    func documents() throws -> [[String]] {
        let tests = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        let tokenizer = CorpusDefaultTokenizer()
        var docs = [[String]]()
        for file in Self.files {
            let data = try Data(contentsOf: tests.appendingPathComponent(file))
            for row in try JSONDecoder().decode(Fixture.self, from: data).cases {
                let tokens = tokenizer.keywordTokens(try #require(row.text ?? row.content))
                if !tokens.isEmpty { docs.append(tokens) }
            }
        }
        try #require(docs.count >= 50)
        return Array(docs.prefix(50))
    }

    static let files = ["Conformance/wordpiece_reference_v1.json", "SharedVectors/word_range_vectors.json"]

    struct Snapshot {
        var table = BM25Weighting.TermFreqTable()
        var lengths = [String: Int]()

        init(_ documents: [String: [String]]) {
            for (id, words) in documents {
                lengths[id] = words.count
                for term in words { table[term, default: [:]][id, default: 0] += 1 }
            }
        }

        func frozenScores(_ terms: [String], additions: Snapshot) -> [String: Double] {
            let average = Double(lengths.values.reduce(0, +)) / Double(lengths.count)
            var result = [String: Double]()
            for term in terms {
                let idf = BM25Weighting.idf(numDocs: lengths.count, docFreq: table[term]?.count ?? 0)
                for snapshot in [self, additions] {
                    for (id, count) in snapshot.table[term, default: [:]] {
                        result[id, default: 0] += Double(BM25Weighting.impact(
                            termFrequency: count, docLength: snapshot.lengths[id, default: 0],
                            idf: idf, averageDocLength: average, parameters: BM25Parameters()))
                    }
                }
            }
            return result
        }

        func scores(_ terms: [String]) -> [String: Double] {
            let n = Double(lengths.count)
            let average = Double(lengths.values.reduce(0, +)) / n
            let p = BM25Parameters()
            var result = [String: Double]()
            for term in terms {
                let df = Double(table[term]?.count ?? 0)
                let idf = log(1 + (n - df + 0.5) / (df + 0.5))
                for (id, count) in table[term, default: [:]] {
                    let length = lengths[id, default: 0]
                    let tf = Double(count)
                    let denom = tf + p.k1 * (1 - p.b + p.b * Double(length) / max(average, 1))
                    result[id, default: 0] += idf * (tf * (p.k1 + 1)) / max(denom, 0.0001)
                }
            }
            return result
        }

        func queries() -> [[String]] {
            let vocabulary = table.keys.sorted { a, b in
                let x = table[a, default: [:]].count, y = table[b, default: [:]].count
                return x == y ? a < b : x > y
            }
            return vocabulary.prefix(24).enumerated().map { i, term in
                Array(vocabulary.prefix(i % 3)) + [term]
            }
        }
    }

    func topTen(_ scores: [String: Double]) -> [String] {
        scores.sorted { a, b in a.value == b.value ? a.key < b.key : a.value > b.value }.prefix(10).map(\.key)
    }

    func overlap(_ a: [String], _ b: [String]) -> Double {
        Double(Set(a).intersection(b).count) / Double(max(a.count, b.count))
    }

    func tieDifferences(_ hits: [SparseHit], _ scores: [String: Double]) -> Int {
        var differences = 0
        for (i, a) in hits.enumerated() {
            for b in hits.dropFirst(i + 1) {
                let first = scores[a.itemID, default: 0], second = scores[b.itemID, default: 0]
                if a.impact == b.impact && first < second || first == second && a.itemID > b.itemID {
                    differences += 1
                }
            }
        }
        return differences
    }
}
