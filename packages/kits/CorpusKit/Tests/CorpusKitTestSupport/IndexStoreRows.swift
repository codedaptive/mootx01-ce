import PersistenceKit

struct MalformedIndexRow: Error {}

package protocol IndexStoreRows {}

package extension IndexStoreRows {
    func termFreqRows(_ storage: any Storage) async throws -> [TermFreqRow] {
        try await storage.rowStore.query(table: "iix_termfreqs", where: nil).map { row in
            guard case .text(let term) = row["term"],
                  case .text(let item) = row["item_id"],
                  case .int(let freq) = row["freq"]
            else { throw MalformedIndexRow() }
            return TermFreqRow(term, item, freq)
        }.sorted()
    }

    func docLenRows(_ storage: any Storage) async throws -> [DocLenRow] {
        try await storage.rowStore.query(table: "iix_doclens", where: nil).map { row in
            guard case .text(let item) = row["item_id"],
                  case .int(let length) = row["length"]
            else { throw MalformedIndexRow() }
            return DocLenRow(item, length)
        }.sorted()
    }

    static var doc1V1: [String] { ["alpha", "alpha", "beta", "gamma"] }

    static var doc2: [String] { ["gamma", "beta"] }

    static var doc1V2: [String] { ["alpha", "beta", "beta", "beta", "delta"] }

    static var firstIndexTermFreqs: [TermFreqRow] { [
        TermFreqRow("alpha", "doc-1", 2), TermFreqRow("beta", "doc-1", 1),
        TermFreqRow("beta", "doc-2", 1), TermFreqRow("gamma", "doc-1", 1),
        TermFreqRow("gamma", "doc-2", 1)
    ] }

    static var firstIndexDocLens: [DocLenRow] { [DocLenRow("doc-1", 4), DocLenRow("doc-2", 2)] }

    static var reIndexTermFreqs: [TermFreqRow] { [
        TermFreqRow("alpha", "doc-1", 1), TermFreqRow("beta", "doc-1", 3),
        TermFreqRow("beta", "doc-2", 1), TermFreqRow("delta", "doc-1", 1),
        TermFreqRow("gamma", "doc-2", 1)
    ] }

    static var reIndexDocLens: [DocLenRow] { [DocLenRow("doc-1", 5), DocLenRow("doc-2", 2)] }
}
