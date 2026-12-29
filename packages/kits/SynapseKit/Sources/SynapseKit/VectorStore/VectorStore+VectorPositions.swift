import PersistenceKit

extension VectorStore {

    /// The logical vector positions stored for `itemIDs`, at every generation.
    ///
    /// Any-generation contract: every `vectors` row whose `item_id` is in
    /// `itemIDs` is returned, whatever its generation (serving, a building
    /// shadow, or a superseded generation not yet reclaimed). No generation
    /// registry is read, no serving-generation predicate is applied, no
    /// resident state is consulted and no shadow admission is taken, so the
    /// call never refuses while a shadow build is open. The read goes only
    /// through `rows`; pass a transaction block's `txn.rowStore` to see rows
    /// staged in that transaction. Rows of one position at several
    /// generations collapse to one key.
    ///
    /// Duplicate ids are read once. The ids are sorted and read through
    /// `RowStore.queryIn`, one statement per `InList.chunkSize` ids. An empty
    /// `itemIDs` returns an empty set without touching storage.
    ///
    /// - Parameters:
    ///   - itemIDs: the item ids whose positions to read.
    ///   - rows: the row store to read from.
    /// - Returns: one `VectorExactKey` per stored (item, vector index, model).
    /// - Throws: `SynapseKitError.decodingFailure` when a matched row's
    ///   `model_id` is missing or not text, or its `vector_index` is missing,
    ///   not an integer, or outside `0...UInt32.max`; a storage error from the
    ///   read is rethrown unchanged.
    public func vectorPositions(itemIDs: [String], in rows: any RowStore) async throws -> Set<VectorExactKey> {
        guard !itemIDs.isEmpty else { return [] }
        let found = try await rows.queryIn(
            table: "vectors",
            column: Column(table: "vectors", name: "item_id"),
            values: Set(itemIDs).sorted().map { TypedValue.text($0) },
            columns: ["item_id", "vector_index", "model_id"]
        )
        return try Self.exactKeys(from: found)
    }
}
