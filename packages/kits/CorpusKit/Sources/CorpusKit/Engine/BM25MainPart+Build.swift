extension BM25MainPart {
    init(termFreqs: BM25Weighting.TermFreqTable, docLengths: [String: Int]) {
        var ids = Set(docLengths.keys)
        for postings in termFreqs.values { ids.formUnion(postings.keys) }
        precondition(ids.count < Int(UInt32.max))
        itemIDs = ids.sorted()
        let lengths = itemIDs.map { item in Int32(clamping: docLengths[item] ?? -1) }
        self.docLengths = lengths
        numDocs = docLengths.count
        totalLength = docLengths.values.reduce(0, +)
        termMapping = BM25Weighting.buildTermIDMap(from: termFreqs).mapping
        let ordinals = Dictionary(uniqueKeysWithValues: itemIDs.enumerated().map { i, id in
            (id, ItemOrdinal(clamping: i))
        })
        var lists = [UInt32: List](minimumCapacity: termMapping.count)
        var counts = Array(repeating: 0, count: itemIDs.count)
        for (term, id) in termMapping {
            guard let frequencies = termFreqs[term], !frequencies.isEmpty else { continue }
            let postings = frequencies.compactMap { item, tf in
                ordinals[item].map { ordinal in
                    counts[Int(ordinal)] += 1
                    return OrdinalPosting(ordinal: ordinal, impact: Int32(clamping: tf))
                }
            }.sorted { lhs, rhs in lhs.ordinal < rhs.ordinal }
            lists[id] = Self.buildList(postings, lengths: lengths)
        }
        postingCount = lists.values.reduce(0) { $0 + $1.postings.count }
        termCounts = counts
        self.lists = lists
    }

    private static func buildList(_ postings: [OrdinalPosting], lengths: [Int32]) -> List {
        var maxima = [Int32]()
        var minima = [Int32]()
        var lasts = [ItemOrdinal]()
        for start in stride(from: 0, to: postings.count, by: invertedIndexBlockSize) {
            let end = min(start + invertedIndexBlockSize, postings.count)
            let block = postings[start..<end]
            maxima.append(block.lazy.map(\.impact).max() ?? 0)
            minima.append(block.lazy.map { post in max(0, lengths[Int(post.ordinal)]) }.min() ?? 0)
            lasts.append(postings[end - 1].ordinal)
        }
        return List(postings: postings, blockMaxTF: maxima, blockMinDL: minima, blockLastOrdinals: lasts,
                    termMaxTF: maxima.max() ?? 0, termMinDL: minima.min() ?? 0)
    }
}
