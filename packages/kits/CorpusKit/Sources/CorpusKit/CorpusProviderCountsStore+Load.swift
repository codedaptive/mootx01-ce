// CorpusProviderCountsStore+Load.swift
// Reads the counts row for a provider key.

import PersistenceKit

extension CorpusProviderCountsStore {

    /// Load the full persisted counts for a provider key, or nil if none.
    public func load(modelID: String, modelVersion: String) async throws -> PersistedCounts? {
        try await load(modelID: modelID, modelVersion: modelVersion, from: storage.rowStore)
    }

    /// Query `corpus_provider_counts` through a caller-supplied row store and
    /// return the decoded row, or nil when no row exists for this key.
    ///
    /// Both the public `load` and the flush guard in `persistCounts` share this
    /// single query definition. `load` passes `storage.rowStore` for standalone
    /// reads. The flush guard passes the caller's transaction row store so the
    /// precondition check reads the same transactional view the write will land
    /// in — writes made earlier in that transaction are visible to the check.
    func load(
        modelID: String,
        modelVersion: String,
        from rowStore: any RowStore
    ) async throws -> PersistedCounts? {
        let rows = try await rowStore.query(
            table: "corpus_provider_counts",
            where: .and([
                .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_counts", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return Self.decode(row)
    }
}
