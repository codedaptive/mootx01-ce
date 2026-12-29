extension BM25MainPart {
    func topK(
        _ scorers: [BM25TermScorer], k: Int, algorithm: InvertedIndex.Algorithm?,
        isLive: (ItemOrdinal) -> Bool, isAllowed: (String) -> Bool
    ) -> [TopKHeap.Entry] {
        var cursors = [PostingCursor]()
        var canPrune = algorithm != nil
        for scorer in scorers {
            guard let id = termMapping[scorer.term], let list = lists[id] else { continue }
            let bound = Int64(scorer.bound(maxTF: list.termMaxTF, minDL: list.termMinDL)) * Int64(invertedIndexQuantScale)
            if scorer.idf < 0 || bound > Int64(Int32.max) { canPrune = false }
            cursors.append(PostingCursor(
                termID: id, termUB: Int32(clamping: bound), queryWeight: invertedIndexQuantScale,
                postings: list.postings, blockMax: list.blockMaxTF, blockLastOrdinal: list.blockLastOrdinals,
                blockMinDL: list.blockMinDL, scorer: scorer
            ))
        }
        if canPrune, let algorithm {
            return InvertedIndex.rank(&cursors, k: k, population: itemIDs.count, algorithm: algorithm, isLive: isLive)
        }
        var scores = [ItemOrdinal: Int64]()
        for var cursor in cursors {
            while let ordinal = cursor.currentOrdinal {
                if isLive(ordinal), isAllowed(itemIDs[Int(ordinal)]) {
                    scores[ordinal, default: 0] += Int64(cursor.queryWeight) * Int64(cursor.currentImpact)
                }
                cursor.advance()
            }
        }
        var heap = TopKHeap(capacity: k, population: scores.count)
        var threshold: Int64 = 0
        for (ordinal, score) in scores { heap.offer(ordinal: ordinal, score: score, threshold: &threshold) }
        return heap.sorted()
    }
}
