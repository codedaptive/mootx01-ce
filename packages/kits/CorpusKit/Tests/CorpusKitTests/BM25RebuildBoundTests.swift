import Testing
@testable import CorpusKit

struct BM25RebuildBoundTests {
    @Test(arguments: [
        (0, 0, 1024, false), (0, 0, 1025, true),
        (20, 10, 1014, false), (20, 10, 1015, true),
        (20_000, 0, 2000, false), (20_000, 0, 2001, true)
    ])
    func passesRebuildBound(main: Int, removed: Int, added: Int, expected: Bool) throws {
        let lengths = Dictionary(uniqueKeysWithValues: (0..<main).map { (String($0), 1) })
        var index = BM25ResidentIndex(termFreqs: ["term": lengths], docLengths: lengths)
        for id in 0..<removed {
            try #require(index.apply(KeywordPostingsChange(
                itemID: String(id), termFrequencies: [:], length: 0, priorTerms: ["term"])) == true)
        }
        for id in 0..<added {
            try #require(index.apply(KeywordPostingsChange(
                itemID: "new-\(id)", termFrequencies: ["term": 1], length: 1, priorTerms: [])) == true)
        }
        #expect(index.passesRebuildBound == expected)
    }
}
