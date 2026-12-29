// CorpusProviderCountsStore+Delete.swift
// Deletes reference records and clears every counts layout.

import PersistenceKit

extension CorpusProviderCountsStore {

    /// A full-corpus provider retrain subsumes its queued deltas. Delete them
    /// in the same transaction that publishes the replacement basis+counts.
    public func deleteReferences(
        modelID: String, modelVersion: String, into rowStore: any RowStore
    ) async throws {
        _ = try await rowStore.delete(
            table: "corpus_provider_count_references",
            where: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion))
            ]))
    }

    /// Delete one exact identity reference through the caller's transaction.
    /// Delayed admission uses this to consume a training-snapshot marker in
    /// the same commit that advances the corresponding content checkpoint.
    public func deleteReference(
        modelID: String, modelVersion: String, contentID: String,
        into rowStore: any RowStore
    ) async throws {
        _ = try await rowStore.delete(
            table: "corpus_provider_count_references",
            where: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion)),
                .eq(Column(table: "corpus_provider_count_references", name: "content_id"),
                    .text(contentID)),
            ]))
    }

    static let resetOrder = [
        "corpus_provider_count_references",
        "corpus_provider_counts",
        "corpus_provider_vocab",
        "corpus_provider_term_dictionary",
        "corpus_provider_term_payload",
    ]

    /// Clear counts and every present term table. Stores below v4 have fewer term tables.
    public func deleteAll() async throws {
        var presentTables = Set<String>()
        for table in Self.resetOrder where try await storage.tableExists(table) {
            presentTables.insert(table)
        }
        try await deleteAll(into: storage.rowStore, presentTables: presentTables)
    }

    /// Use only the supplied handle inside a caller's transaction.
    func deleteAll(into rowStore: any RowStore, presentTables: Set<String>) async throws {
        for table in Self.resetOrder where presentTables.contains(table) {
            _ = try await rowStore.delete(table: table, where: .isTrue)
        }
    }
}
