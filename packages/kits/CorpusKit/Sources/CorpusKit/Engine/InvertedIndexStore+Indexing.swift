import PersistenceKit

extension InvertedIndexStore {
    public func index(itemID: String, tokens: [String]) async throws {
        await beginWrites()
        do {
            let change = try await storage.transaction(isolation: .serializable) { txn in
                try await self.index(itemID: itemID, tokens: tokens, into: txn.rowStore)
            }
            commitWrites([change])
        } catch {
            abandonWrites()
            throw error
        }
    }

    func index(
        itemID: String, tokens: [String], into rowStore: any RowStore
    ) async throws -> KeywordPostingsChange {
        var tf = [String: Int]()
        for token in tokens { tf[token, default: 0] += 1 }
        let prior = try await Self.priorTerms(itemID: itemID, rows: rowStore)
        let length = try await Self.priorLength(itemID: itemID, rows: rowStore)
        try await Self.replaceDurableRows(itemID: itemID, tf: tf, docLen: tokens.count, rows: rowStore)
        let delta = try await Self.countsDelta(itemID: itemID, prior: Set(prior), oldLength: length,
                                              next: Set(tf.keys), length: tokens.count, rows: rowStore)
        return KeywordPostingsChange(itemID: itemID, termFrequencies: tf, length: tokens.count,
                                     priorTerms: prior, countsDelta: delta)
    }

    private static func replaceDurableRows(
        itemID: String, tf: [String: Int], docLen: Int,
        rows: any RowStore
    ) async throws {
        try await deleteRows(itemID: itemID, rows: rows)

        guard !tf.isEmpty else { return }

        for (term, freq) in tf {
            _ = try await rows.insert(
                table: "iix_termfreqs",
                values: [
                    "term": .text(term),
                    "item_id": .text(itemID),
                    "freq": .int(Int64(freq))
                ]
            )
        }
        _ = try await rows.insert(
            table: "iix_doclens",
            values: [
                "item_id": .text(itemID),
                "length": .int(Int64(docLen))
            ]
        )
    }
}
