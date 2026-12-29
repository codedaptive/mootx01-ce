extension BM25ResidentIndex {
    func corpusCounts(after changes: [KeywordPostingsChange]) -> KeywordCorpusCounts {
        var result = corpusCounts
        var deltas = [String: Int]()
        var replaced = Set<ItemOrdinal>()
        var seen = Set<String>()
        for change in changes.reversed() where seen.insert(change.itemID).inserted {
            if let old = overlay.docs[change.itemID] {
                result.documents -= 1
                result.totalLength -= old.length
                for term in old.tf.keys { deltas[term, default: 0] -= 1 }
            } else if let ordinal = main.ordinal(of: change.itemID), isLive(ordinal) {
                let length = main.docLengths[Int(ordinal)]
                if length >= 0 {
                    result.documents -= 1
                    result.totalLength -= Int(length)
                }
                replaced.insert(ordinal)
            }
            if !change.termFrequencies.isEmpty {
                result.documents += 1
                result.totalLength += change.length
                for term in change.termFrequencies.keys { deltas[term, default: 0] += 1 }
            }
        }
        subtractMainPostings(replaced, from: &deltas)
        for (term, delta) in deltas where delta != 0 {
            result.postings += delta
            let before = documentFrequency(of: term)
            if before == 0 { result.distinctTerms += 1 }
            if before + delta == 0 { result.distinctTerms -= 1 }
        }
        return result
    }

    private func subtractMainPostings(_ replaced: Set<ItemOrdinal>, from deltas: inout [String: Int]) {
        guard !replaced.isEmpty else { return }
        for (term, id) in main.termMapping {
            guard let postings = main.lists[id]?.postings else { continue }
            for posting in postings where replaced.contains(posting.ordinal) {
                deltas[term, default: 0] -= 1
            }
        }
    }
}
