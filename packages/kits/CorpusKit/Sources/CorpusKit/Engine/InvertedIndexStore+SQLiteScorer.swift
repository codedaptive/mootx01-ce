import PersistenceKit

extension InvertedIndexStore {
    func sqliteScore(_ terms: [String], k: Int, parameters: BM25Parameters,
                     counts: KeywordCorpusCounts, isAllowed: (String) -> Bool) async throws -> [SparseHit] {
        let rows = storage.rowStore
        let postings = try await rows.queryIn(
            table: "iix_termfreqs", column: Column(table: "iix_termfreqs", name: "term"),
            values: Set(terms).map { .text($0) })
        var frequencies = BM25Weighting.TermFreqTable()
        var items = Set<String>()
        for row in postings {
            guard case .text(let term) = row["term"], case .text(let item) = row["item_id"],
                  case .int(let frequency) = row["freq"] else { continue }
            frequencies[term, default: [:]][item] = Int(frequency)
            items.insert(item)
        }
        let documents = try await rows.queryIn(
            table: "iix_doclens", column: Column(table: "iix_doclens", name: "item_id"),
            values: items.map { .text($0) })
        var lengths = [String: Int]()
        for row in documents {
            guard case .text(let item) = row["item_id"], case .int(let length) = row["length"] else { continue }
            lengths[item] = Int(length)
        }
        var index = BM25ResidentIndex(termFreqs: frequencies, docLengths: lengths)
        index.documentCount = counts.documents
        index.totalLength = counts.totalLength
        return index.rank(terms, k: k, parameters: parameters, algorithm: nil, isAllowed: isAllowed)
    }
}
