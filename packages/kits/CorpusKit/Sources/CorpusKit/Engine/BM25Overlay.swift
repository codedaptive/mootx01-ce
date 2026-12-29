struct BM25Overlay: Sendable {
    typealias Document = (tf: [String: Int], length: Int)
    private(set) var postingCount = 0
    private(set) var docs = [String: Document]()
    private(set) var postings = BM25Weighting.TermFreqTable()

    mutating func remove(_ item: String) {
        guard let doc = docs.removeValue(forKey: item) else { return }
        postingCount -= doc.tf.count
        for term in doc.tf.keys {
            postings[term]?[item] = nil
            if postings[term]?.isEmpty == true { postings[term] = nil }
        }
    }

    mutating func insert(_ change: KeywordPostingsChange) {
        postingCount += change.termFrequencies.count
        docs[change.itemID] = (change.termFrequencies, change.length)
        for (term, tf) in change.termFrequencies {
            postings[term, default: [:]][change.itemID] = tf
        }
    }

    func scan(_ scorers: [BM25TermScorer], isAllowed: (String) -> Bool) -> [String: Int64] {
        var scores = [String: Int64]()
        for scorer in scorers {
            guard let matches = postings[scorer.term] else { continue }
            for (item, tf) in matches where isAllowed(item) {
                guard let doc = docs[item] else { continue }
                scores[item, default: 0] += Int64(invertedIndexQuantScale) * Int64(scorer.impact(tf: tf, length: doc.length))
            }
        }
        return scores
    }
}
