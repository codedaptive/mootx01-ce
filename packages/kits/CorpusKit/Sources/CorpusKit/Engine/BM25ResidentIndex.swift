public struct BM25ResidentIndex: Sendable {
    let main: BM25MainPart
    var overlay = BM25Overlay()
    var tombstones: [UInt64]
    var docFreqDelta = [String: Int]()

    public internal(set) var documentCount: Int
    public internal(set) var totalLength: Int
    var overlayDocumentCount: Int { overlay.docs.count }
    var tombstoneCount = 0
    var postingCount: Int
    var distinctTermCount: Int

    var corpusCounts: KeywordCorpusCounts {
        KeywordCorpusCounts(documents: documentCount, totalLength: totalLength,
                            postings: postingCount, distinctTerms: distinctTermCount)
    }

    public init(termFreqs: BM25Weighting.TermFreqTable, docLengths: [String: Int]) {
        main = BM25MainPart(termFreqs: termFreqs, docLengths: docLengths)
        postingCount = main.postingCount
        distinctTermCount = main.lists.count
        documentCount = main.numDocs
        totalLength = main.totalLength
        tombstones = Array(repeating: 0, count: (main.itemIDs.count + 63) / 64)
    }

    public func documentFrequency(of term: String) -> Int {
        let count = main.termMapping[term].flatMap { id in main.lists[id]?.postings.count } ?? 0
        return count + docFreqDelta[term, default: 0]
    }

    func isLive(_ ordinal: ItemOrdinal) -> Bool {
        tombstones[Int(ordinal) / 64] & (1 << (ordinal % 64)) == 0
    }
}
