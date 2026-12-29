import Testing
@testable import CorpusKit

@Suite struct BM25FootprintTests {
    @Test(arguments: [
        (0, 0, 0, 0), (10, 4, 3, 920), (1, 0, 0, 12),
        (0, 1, 0, 128), (0, 0, 1, 96), (Int.max, 0, 0, Int.max),
        (-1, 1, 0, 128)
    ])
    func footprint(_ row: (Int, Int, Int, Int)) {
        #expect(BM25ResidentIndex.footprint(postings: row.0, distinctTerms: row.1, documents: row.2) == row.3)
    }

    @Test(arguments: [
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: [])], 720),
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: []),
          KeywordPostingsChange(itemID: "c", termFrequencies: ["red": 2], length: 2, priorTerms: ["green"])], 720),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: ["green": 1], length: 1, priorTerms: ["red", "blue"])], 720),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: [:], length: 0, priorTerms: ["red", "blue"])], 484),
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: []),
          KeywordPostingsChange(itemID: "c", termFrequencies: [:], length: 0, priorTerms: ["green"])], 484),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: ["green": 1], length: 1, priorTerms: ["red", "blue"]),
          KeywordPostingsChange(itemID: "a", termFrequencies: ["red": 2], length: 2, priorTerms: ["green"])], 720)
    ])
    func heldFootprintAfter(_ row: ([KeywordPostingsChange], Int)) {
        var index = BM25ResidentIndex(termFreqs: ["red": ["a": 1], "blue": ["a": 1, "b": 1]],
                                      docLengths: ["a": 2, "b": 1])
        let predicted = index.heldFootprint(after: row.0)
        for change in row.0 {
            let applied = index.apply(change)
            #expect(applied)
        }
        #expect(predicted == row.1)
        #expect(index.heldFootprint == row.1)
    }

    @Test(arguments: [
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: [])], 3, 4, 4, 3),
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: []),
          KeywordPostingsChange(itemID: "c", termFrequencies: ["red": 2], length: 2, priorTerms: ["green"])], 3, 5, 4, 2),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: ["green": 1], length: 1, priorTerms: ["red", "blue"])], 2, 2, 2, 2),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: [:], length: 0, priorTerms: ["red", "blue"])], 1, 1, 1, 1),
        ([KeywordPostingsChange(itemID: "c", termFrequencies: ["green": 1], length: 1, priorTerms: []),
          KeywordPostingsChange(itemID: "c", termFrequencies: [:], length: 0, priorTerms: ["green"])], 2, 3, 3, 2),
        ([KeywordPostingsChange(itemID: "a", termFrequencies: ["green": 1], length: 1, priorTerms: ["red", "blue"]),
          KeywordPostingsChange(itemID: "a", termFrequencies: ["red": 2], length: 2, priorTerms: ["green"])], 2, 3, 2, 2)
    ])
    func corpusCounts(_ row: ([KeywordPostingsChange], Int, Int, Int, Int)) {
        var index = BM25ResidentIndex(termFreqs: ["red": ["a": 1], "blue": ["a": 1, "b": 1]],
                                      docLengths: ["a": 2, "b": 1])
        for change in row.0 {
            let applied = index.apply(change)
            #expect(applied)
        }
        #expect(index.corpusCounts == KeywordCorpusCounts(documents: row.1, totalLength: row.2,
                                                          postings: row.3, distinctTerms: row.4))
    }
}
