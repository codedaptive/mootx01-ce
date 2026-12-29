// CorpusProviderCoverageStore+Clear.swift
// Removes coverage rows for one content ID or for all content.

import PersistenceKit

extension CorpusProviderCoverageStore {

    /// Remove one content's coverage rows (the removal/expunge path).
    public func clear(contentID: CorpusContentID) async throws {
        try await clear(contentID: contentID, into: storage.rowStore)
    }

    /// Delete one content ID's coverage through the caller's row store.
    func clear(contentID: CorpusContentID, into rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(
            table: "corpus_provider_coverage",
            where: .eq(Column(table: "corpus_provider_coverage", name: "content_id"),
                       .text(contentID)))
    }

    /// Remove every coverage row (recall-index destruction).
    public func clearAll() async throws {
        try await clearAll(into: storage.rowStore)
    }

    /// Delete all coverage through the caller's row store.
    func clearAll(into rowStore: any RowStore) async throws {
        _ = try await rowStore.delete(
            table: "corpus_provider_coverage", where: .isTrue)
    }
}
