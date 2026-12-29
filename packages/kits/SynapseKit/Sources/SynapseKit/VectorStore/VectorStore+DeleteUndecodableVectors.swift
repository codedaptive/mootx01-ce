import PersistenceKit

extension VectorStore {

    /// Delete the `vectors` rows of `itemIDs` whose key does not decode, at
    /// every generation.
    ///
    /// A key does not decode when the row's `model_id` is missing or not text,
    /// or its `vector_index` is missing, not an integer, or outside
    /// `0...UInt32.max`. Only the key decides: a row with a decodable key stays
    /// even when its payload is malformed. A row whose `item_id` is not text
    /// matches no item id and is out of reach of this call.
    ///
    /// The read and the deletes go only through `rows`; pass a transaction
    /// block's `txn.rowStore` to make them part of that transaction. No
    /// generation registry is read, no shadow admission is taken and no
    /// resident state is touched: resident state learns of the deletes from
    /// the storage's commit notifications.
    ///
    /// Duplicate ids are read once. An empty `itemIDs` returns 0 without
    /// touching storage.
    ///
    /// - Parameters:
    ///   - itemIDs: the item ids whose undecodable rows to delete.
    ///   - rows: the row store to read from and delete through.
    /// - Returns: the number of rows deleted.
    /// - Throws: a storage error from the read or a delete, unchanged.
    public func deleteUndecodableVectors(itemIDs: [String], in rows: any RowStore) async throws -> Int {
        guard !itemIDs.isEmpty else { return 0 }
        let found = try await rows.queryIn(
            table: "vectors",
            column: Column(table: "vectors", name: "item_id"),
            values: Set(itemIDs).sorted().map { TypedValue.text($0) },
            columns: ["id", "item_id", "vector_index", "model_id"]
        )
        return try await rows.deleteIn(
            table: "vectors",
            column: Column(table: "vectors", name: "id"),
            values: found.filter { Self.decodableExactKey(from: $0) == nil }.compactMap { $0["id"] }
        )
    }
}
