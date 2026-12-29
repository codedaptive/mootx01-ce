extension BM25ResidentIndex {
    func rank(
        _ terms: [String], k: Int, parameters: BM25Parameters, algorithm: InvertedIndex.Algorithm?,
        isAllowed: (String) -> Bool
    ) -> [SparseHit] {
        guard k > 0, documentCount > 0 else { return [] }
        let average = Double(totalLength) / Double(documentCount)
        var seen = Set<String>()
        var scorers = [BM25TermScorer]()
        for term in terms where seen.insert(term).inserted {
            let df = documentFrequency(of: term)
            guard df > 0 else { continue }
            scorers.append(BM25TermScorer(term: term, idf: BM25Weighting.idf(numDocs: documentCount, docFreq: df),
                                          averageDocLength: average, parameters: parameters, docLengths: main.docLengths))
        }
        guard !scorers.isEmpty else { return [] }
        let primary = main.topK(scorers, k: k, algorithm: algorithm, isLive: isLive, isAllowed: isAllowed)
        var scores = overlay.scan(scorers, isAllowed: isAllowed)
        for hit in primary { scores[main.itemIDs[Int(hit.ordinal)]] = hit.score }
        return scores.sorted { lhs, rhs in
            lhs.value == rhs.value ? lhs.key < rhs.key : lhs.value > rhs.value
        }.filter { $0.value > 0 }.prefix(k).map { item, score in
            SparseHit(itemID: item, impact: Float(score) / Float(invertedIndexQuantScale))
        }
    }
}
