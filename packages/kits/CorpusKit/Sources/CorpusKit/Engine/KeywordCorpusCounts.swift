struct KeywordCorpusCounts: Sendable, Equatable {
    var documents: Int
    var totalLength: Int
    var postings: Int
    var distinctTerms: Int

    static let zero = KeywordCorpusCounts(documents: 0, totalLength: 0, postings: 0, distinctTerms: 0)

    mutating func add(_ delta: KeywordCorpusCounts) {
        documents += delta.documents
        totalLength += delta.totalLength
        postings += delta.postings
        distinctTerms += delta.distinctTerms
    }
}
