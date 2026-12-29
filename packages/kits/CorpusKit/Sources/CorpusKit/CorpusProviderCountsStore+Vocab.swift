// CorpusProviderCountsStore+Vocab.swift
// The term-keyed v3 vocabulary rows.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    // MARK: - Term-keyed vocabulary

    /// Replace the stored vocabulary for a provider key with `terms`.
    ///
    /// Delete-then-insert inside the caller's row store so a retrain becomes
    /// visible atomically with its counts and basis rows, and never leaves a
    /// union of an old and new generation. Each bound value is one term's
    /// vector (8192 B for RandomIndexing), so no single bind scales with
    /// vocabulary — which is the entire point of the table.
    public func replaceVocab(
        modelID: String,
        modelVersion: String,
        terms: [(term: String, vector: Data)],
        into rowStore: any RowStore
    ) async throws {
        try await deleteVocab(modelID: modelID, modelVersion: modelVersion, into: rowStore)
        for entry in terms {
            _ = try await rowStore.upsert(
                table: "corpus_provider_vocab",
                values: [
                    "model_id": .text(modelID),
                    "model_version": .text(modelVersion),
                    "term": .text(entry.term),
                    "vector": .blob(entry.vector)
                ],
                conflictColumns: ["model_id", "model_version", "term"]
            )
        }
    }

    /// Every stored term/vector pair for a provider key.
    ///
    /// Returns an EMPTY array both when the provider has no vocabulary and
    /// when this estate predates the term table — callers must treat empty as
    /// "fall back to the legacy blob", never as "the vocabulary is empty".
    /// Order is unspecified: the blob writer sorts by UTF-8 bytes for
    /// cross-port determinism, but the reader builds a dictionary and is
    /// order-independent.
    public func loadVocab(
        modelID: String, modelVersion: String
    ) async throws -> [(term: String, vector: Data)] {
        try await loadVocab(modelID: modelID, modelVersion: modelVersion, from: storage.rowStore)
    }

    /// Read the v3 fallback from the same view as the counts header.
    func loadVocab(
        modelID: String, modelVersion: String, from rowStore: any RowStore
    ) async throws -> [(term: String, vector: Data)] {
        let rows = try await rowStore.query(
            table: "corpus_provider_vocab",
            where: .and([
                .eq(Column(table: "corpus_provider_vocab", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_vocab", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        return rows.compactMap { row in
            guard case let .text(term) = row["term"] ?? .null,
                  case let .blob(vector) = row["vector"] ?? .null
            else { return nil }
            return (term: term, vector: vector)
        }
    }

    /// Drop the stored vocabulary for a provider key.
    public func deleteVocab(
        modelID: String, modelVersion: String, into rowStore: any RowStore
    ) async throws {
        _ = try await rowStore.delete(
            table: "corpus_provider_vocab",
            where: .and([
                .eq(Column(table: "corpus_provider_vocab", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_vocab", name: "model_version"), .text(modelVersion))
            ])
        )
    }
}
