import PersistenceKit

extension InvertedIndexStore {
    /// Every postings write includes a document length, so its key identifies
    /// indexed items without fetching the terms for each document.
    func indexedItemIDs(among itemIDs: [String]) async throws -> Set<String> {
        guard !itemIDs.isEmpty else { return [] }
        let lengths = try await storage.rowStore.queryIn(
            table: "iix_doclens", column: Column(table: "iix_doclens", name: "item_id"),
            values: itemIDs.map(TypedValue.text), columns: ["item_id"])
        return Set(lengths.compactMap { row -> String? in
            guard case let .text(id)? = row["item_id"] else { return nil }
            return id
        })
    }
}
