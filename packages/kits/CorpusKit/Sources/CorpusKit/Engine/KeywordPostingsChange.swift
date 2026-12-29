public struct KeywordPostingsChange: Sendable, Equatable {
    public let itemID: String
    public let termFrequencies: [String: Int]
    public let length: Int
    public let priorTerms: [String]?
    let countsDelta: KeywordCorpusCounts?

    public init(itemID: String, termFrequencies: [String: Int], length: Int, priorTerms: [String]?) {
        self.init(itemID: itemID, termFrequencies: termFrequencies, length: length,
                  priorTerms: priorTerms, countsDelta: nil)
    }

    init(itemID: String, termFrequencies: [String: Int], length: Int,
         priorTerms: [String]?, countsDelta: KeywordCorpusCounts?) {
        self.countsDelta = countsDelta
        self.itemID = itemID
        self.termFrequencies = termFrequencies
        self.length = length
        self.priorTerms = priorTerms
    }
}
