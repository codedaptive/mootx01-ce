extension BM25ResidentIndex {
    public mutating func apply(_ change: KeywordPostingsChange) -> Bool {
        guard let terms = change.priorTerms else { return false }
        let prior = Set(terms)
        if let doc = overlay.docs[change.itemID] {
            guard prior == Set(doc.tf.keys) else { return false }
            overlay.remove(change.itemID)
            documentCount -= 1
            totalLength -= doc.length
        } else if let ordinal = main.ordinal(of: change.itemID), isLive(ordinal) {
            guard prior.count == main.termCounts[Int(ordinal)],
                  prior.allSatisfy({ term in main.contains(term, at: ordinal) }) else { return false }
            tombstones[Int(ordinal) / 64] |= 1 << (ordinal % 64)
            tombstoneCount += 1
            let length = main.docLengths[Int(ordinal)]
            if length >= 0 {
                documentCount -= 1
                totalLength -= Int(length)
            }
        } else if !prior.isEmpty {
            return false
        }
        updateFrequencies(prior: prior, next: change.termFrequencies)
        if !change.termFrequencies.isEmpty {
            overlay.insert(change)
            documentCount += 1
            totalLength += change.length
        }
        return true
    }

    private mutating func updateFrequencies(prior: Set<String>, next: [String: Int]) {
        postingCount += next.count - prior.count
        for term in prior where next[term] == nil {
            if documentFrequency(of: term) == 1 { distinctTermCount -= 1 }
            docFreqDelta[term, default: 0] -= 1
        }
        for term in next.keys where !prior.contains(term) {
            if documentFrequency(of: term) == 0 { distinctTermCount += 1 }
            docFreqDelta[term, default: 0] += 1
        }
    }
}
