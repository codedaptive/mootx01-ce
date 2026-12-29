import Testing
import Foundation
@testable import CorpusKit

private struct XorShift64 {
    var state: UInt64

    mutating func draw(_ lo: Int, _ hi: Int) -> Int {
        state ^= state << 13
        state ^= state >> 7
        state ^= state << 17
        return lo + Int(state % UInt64(hi - lo + 1))
    }
}

private struct BM25CanonicalFile: Codable, Equatable {
    struct Term: Codable, Equatable {
        let term: String
        let df: Int
        let idfBits: String
        let maxTf: Int
        let minDl: Int
        let bound: Int32
    }

    struct Vector: Codable, Equatable {
        let term: String
        let item: String
        let tf: Int
        let dl: Int
        let impact: Int32
    }

    let schemaVersion: String
    let seed: String
    let numDocs: Int
    let numTerms: Int
    let k1: Double
    let b: Double
    let quantScale: Int32
    let totalLength: Int
    let avgdlBits: String
    let terms: [Term]
    let vectors: [Vector]
}

@Suite("BM25 cross-language bit-identity (W1)")
struct BM25ConformanceTests {
    private let seed: UInt64 = 0xDB25_0001
    private let parameters = BM25Parameters(k1: 1.2, b: 0.75)

    private func buildFixture() -> (BM25Weighting.TermFreqTable, [String: Int]) {
        var rng = XorShift64(state: seed)
        let ids = (0..<240).map { i in String(format: "d%03d", i) }
        var lengths = [String: Int]()
        for id in ids { lengths[id] = rng.draw(5, 400) }
        var table = BM25Weighting.TermFreqTable()
        for i in 0..<60 {
            let target = rng.draw(1, ids.count)
            var postings = [String: Int]()
            for id in ids where rng.draw(1, ids.count) <= target { postings[id] = rng.draw(1, 30) }
            if postings.isEmpty { postings[ids[0]] = rng.draw(1, 30) }
            table[String(format: "t%03d", i)] = postings
        }
        return (table, lengths)
    }

    private func buildCanonicalVectors(_ table: BM25Weighting.TermFreqTable, _ lengths: [String: Int]) -> BM25CanonicalFile {
        let total = lengths.values.reduce(0, +)
        let average = Double(total) / Double(lengths.count)
        var terms = [BM25CanonicalFile.Term]()
        var vectors = [BM25CanonicalFile.Vector]()
        for (term, postings) in table.sorted(by: { lhs, rhs in lhs.key < rhs.key }) {
            let idf = BM25Weighting.idf(numDocs: lengths.count, docFreq: postings.count)
            let maximum = postings.values.max() ?? 0
            let minimum = postings.keys.compactMap { id in lengths[id] }.min() ?? 0
            let bound = BM25Weighting.impactBound(maxTermFrequency: maximum, minDocLength: minimum,
                                                 idf: idf, averageDocLength: average, parameters: parameters)
            terms.append(.init(term: term, df: postings.count, idfBits: String(format: "0x%016llX", idf.bitPattern),
                               maxTf: maximum, minDl: minimum, bound: bound))
            for (item, tf) in postings.sorted(by: { lhs, rhs in lhs.key < rhs.key }) {
                let dl = lengths[item, default: 0]
                let impact = BM25Weighting.impact(termFrequency: tf, docLength: dl, idf: idf,
                                                  averageDocLength: average, parameters: parameters)
                vectors.append(.init(term: term, item: item, tf: tf, dl: dl, impact: impact))
            }
        }
        return BM25CanonicalFile(schemaVersion: "2", seed: String(format: "0x%016llX", seed),
                                 numDocs: lengths.count, numTerms: table.count, k1: parameters.k1, b: parameters.b,
                                 quantScale: invertedIndexQuantScale, totalLength: total,
                                 avgdlBits: String(format: "0x%016llX", average.bitPattern), terms: terms, vectors: vectors)
    }

    @Test("production build path matches canonical impact vectors")
    func productionMatchesCanonical() throws {
        let url = try #require(Bundle.module.url(forResource: "bm25_impact_vectors", withExtension: "json",
                                                 subdirectory: "SharedVectors"))
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let canonical = try decoder.decode(BM25CanonicalFile.self, from: Data(contentsOf: url))
        let (table, lengths) = buildFixture()
        let generated = buildCanonicalVectors(table, lengths)
        #expect(generated == canonical)
        let pinnedImpactFingerprint = canonical.vectors.reduce(UInt64(14695981039346656037)) { hash, row in
            (hash ^ UInt64(UInt32(bitPattern: row.impact))) &* 1099511628211
        }
        #expect(pinnedImpactFingerprint == 0xfcf7cc578b7cd992)
        let fresh = BM25Weighting.build(termFreqs: table, docLengths: lengths, parameters: parameters)
        let groups = Dictionary(grouping: canonical.vectors, by: \.term)
        for term in canonical.terms {
            let pairs = BM25Weighting.queryPairs(queryTerms: [term.term], termMapping: fresh.termMapping)
            let hits = fresh.index.exhaustiveScan(query: pairs, k: canonical.numDocs)
            let expected = groups[term.term, default: []].map { row in SparseHit(itemID: row.item, impact: Float(row.impact)) }
            #expect(hits.sorted { lhs, rhs in lhs.itemID < rhs.itemID } == expected)
        }
    }
}
