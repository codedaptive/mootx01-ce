import PersistenceKit

extension BasisStore {
    /// The `trained_chunk_count` of the persisted basis for a provider key, or nil
    /// when the key has no row in `corpus_provider_basis_meta`. Reads that one
    /// metadata row and never `corpus_provider_basis`, so the cost is independent
    /// of the basis size.
    ///
    /// Use this wherever only the count or the presence of a basis is needed
    /// (drain status, growth gates, bootstrap checks); `load` is for callers
    /// that need the blob itself.
    public func trainedChunkCount(modelID: String, modelVersion: String) async throws -> Int? {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis_meta",
            where: .and([
                .eq(Column(table: "corpus_provider_basis_meta", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_basis_meta", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [], limit: 1, offset: nil, columns: ["trained_chunk_count"])
        guard case let .int(count)? = rows.first?["trained_chunk_count"] else { return nil }
        return Int(count)
    }
}
