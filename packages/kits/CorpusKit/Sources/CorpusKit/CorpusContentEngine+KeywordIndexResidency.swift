extension CorpusContentEngine {
    public var keywordIndexResidency: KeywordIndexResidency {
        get async { await invertedIndex.residency }
    }
}
