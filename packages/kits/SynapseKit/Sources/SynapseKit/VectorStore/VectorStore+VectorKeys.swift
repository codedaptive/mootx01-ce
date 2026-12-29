import PersistenceKit

extension VectorStore {

    /// The logical vector positions stored under (`modelID`, `vectorIndex`,
    /// `modelVersion`), at every generation.
    ///
    /// Any-generation contract: every `vectors` row matching all three
    /// values is returned, whatever its generation (serving, a building
    /// shadow, or a superseded generation not yet reclaimed). No generation
    /// registry is read, no serving-generation predicate is applied, no
    /// resident state is consulted and no shadow admission is taken, so the
    /// call never refuses while a shadow build is open. The read is one
    /// statement through `rows`; pass a transaction block's `txn.rowStore` to
    /// see rows staged in that transaction. Rows of one position at several
    /// generations collapse to one key.
    ///
    /// - Parameters:
    ///   - modelID: the model the rows were written under.
    ///   - vectorIndex: the vector index to match; must be non-negative.
    ///   - modelVersion: the model version to match.
    ///   - rows: the row store to read from.
    /// - Returns: one `VectorExactKey` per matching stored position.
    /// - Throws: `SynapseKitError.invalidPayload` for a negative
    ///   `vectorIndex`, before any read; `SynapseKitError.decodingFailure`
    ///   when a matched row's `vector_index` is not an integer or is outside
    ///   `0...UInt32.max` (matched only by a `vectorIndex` above
    ///   `UInt32.max`); a storage error from the read is rethrown unchanged. A
    ///   matched row whose `item_id` is missing or not text is skipped, not an
    ///   error.
    public func vectorKeys(
        modelID: String,
        vectorIndex: Int,
        modelVersion: String,
        in rows: any RowStore
    ) async throws -> Set<VectorExactKey> {
        guard vectorIndex >= 0 else {
            throw SynapseKitError.invalidPayload("vectorIndex must be non-negative, got \(vectorIndex)")
        }
        let found = try await rows.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(vectorIndex))),
                .eq(Column(table: "vectors", name: "model_version"), .text(modelVersion)),
            ]),
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: ["item_id", "vector_index", "model_id"]
        )
        return try Self.exactKeys(from: found.filter {
            if case .text = $0["item_id"] { return true }
            return false
        })
    }
}
