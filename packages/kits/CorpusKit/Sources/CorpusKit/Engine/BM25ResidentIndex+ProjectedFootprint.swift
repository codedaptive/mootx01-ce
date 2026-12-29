extension BM25ResidentIndex {
    func heldFootprint(after changes: [KeywordPostingsChange]) -> Int {
        var postings = main.postingCount + overlay.postingCount
        var terms = main.lists.count + overlay.postings.count
        var documents = main.itemIDs.count + overlay.docs.count
        var seen = Set<String>()
        var deltas = [String: Int]()
        for change in changes.reversed() where seen.insert(change.itemID).inserted {
            if let old = overlay.docs[change.itemID] {
                documents -= 1
                postings -= old.tf.count
                for term in old.tf.keys { deltas[term, default: 0] -= 1 }
            }
            if !change.termFrequencies.isEmpty {
                documents += 1
                postings += change.termFrequencies.count
                for term in change.termFrequencies.keys { deltas[term, default: 0] += 1 }
            }
        }
        for (term, delta) in deltas where delta != 0 {
            let before = overlay.postings[term]?.count ?? 0
            if before == 0 { terms += 1 }
            if before + delta == 0 { terms -= 1 }
        }
        return Self.footprint(postings: postings, distinctTerms: terms, documents: documents)
    }
}
