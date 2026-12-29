// CorpusProviderCountsStore+TermPayloads.swift
// Reads and drops a model's v4 term payloads.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    /// Every stored term/vector pair for a model from the v4 integer-keyed
    /// pair. EMPTY both when the model has no v4 rows and when the estate
    /// predates v4 — callers treat empty as "fall back to v3 rows / blob",
    /// never as "the vocabulary is empty".
    public func loadTermPayloads(
        modelID: String
    ) async throws -> [(term: String, vector: Data)] {
        try await loadTermPayloads(modelID: modelID, from: storage.rowStore)
    }

    /// Read both halves of the v4 layout through the caller's handle.
    func loadTermPayloads(
        modelID: String, from rowStore: any RowStore
    ) async throws -> [(term: String, vector: Data)] {
        guard let model = Self.modelRegistry[modelID] else { return [] }
        let payloadRows = try await rowStore.query(
            table: "corpus_provider_term_payload",
            where: .eq(Column(table: "corpus_provider_term_payload", name: "model_id"),
                       .int(Int64(model))),
            orderBy: [], limit: nil, offset: nil)
        guard !payloadRows.isEmpty else { return [] }

        // Join-free: dictionary filtered by this model's bit, id → term.
        var termByID: [Int64: String] = [:]
        let dictRows = try await rowStore.query(
            table: "corpus_provider_term_dictionary",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let bit = Int64(1) << Int64(model)
        for row in dictRows {
            guard case let .int(id) = row["term_id"] ?? .null,
                  case let .text(term) = row["term"] ?? .null,
                  case let .int(models) = row["models"] ?? .null,
                  models & bit != 0
            else { continue }
            termByID[id] = term
        }

        return payloadRows.compactMap { row in
            guard case let .int(id) = row["term_id"] ?? .null,
                  case let .blob(vector) = row["vector"] ?? .null,
                  let term = termByID[id]
            else { return nil }
            return (term: term, vector: vector)
        }
    }

    /// Drop a model's v4 payload rows and remove its claim from the term dictionary.
    /// Dictionary rows whose bitmask reaches zero after the bit is cleared are deleted:
    /// a term row carries text from corpus content, and content that is gone must not
    /// remain reachable through any derived structure. Rows with a non-zero remaining
    /// bitmask are updated in place — those terms are still claimed by at least one
    /// other model.
    public func deleteTermPayloads(
        modelID: String, into rowStore: any RowStore
    ) async throws {
        guard let model = Self.modelRegistry[modelID] else { return }
        let bit = Int64(1) << Int64(model)
        _ = try await rowStore.delete(
            table: "corpus_provider_term_payload",
            where: .eq(Column(table: "corpus_provider_term_payload", name: "model_id"),
                       .int(Int64(model))))
        let dictRows = try await rowStore.query(
            table: "corpus_provider_term_dictionary",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        for row in dictRows {
            guard case let .int(id) = row["term_id"] ?? .null,
                  case let .text(term) = row["term"] ?? .null,
                  case let .int(models) = row["models"] ?? .null,
                  models & bit != 0
            else { continue }
            let clearedModels = models & ~bit
            if clearedModels == 0 {
                // No model claims this term any longer. Delete the row: the term
                // text belongs to content that is no longer in the corpus, and
                // deleted content must not remain reachable through any derived structure.
                _ = try await rowStore.delete(
                    table: "corpus_provider_term_dictionary",
                    where: .eq(Column(table: "corpus_provider_term_dictionary", name: "term_id"),
                               .int(id)))
            } else {
                // At least one other model still claims this term. Clear only this
                // model's bit and update the row in place.
                _ = try await rowStore.upsert(
                    table: "corpus_provider_term_dictionary",
                    values: [
                        "term_id": .int(id),
                        "term": .text(term),
                        "models": .int(clearedModels)
                    ],
                    conflictColumns: ["term_id"])
            }
        }
    }
}
