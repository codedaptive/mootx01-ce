// CorpusProviderCountsStore+ReplaceTermPayloads.swift
// Replaces a model's v4 term payloads and maintains the term dictionary.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    // MARK: - Integer-keyed term pair (v4)

    /// Replace the stored per-term payloads for a model with `terms`,
    /// maintaining the term dictionary (string stored once, bitmask updated).
    /// Terms absent from the incoming set have this model's bit cleared in
    /// their dictionary row; rows whose bitmask reaches zero are deleted so
    /// content that has been removed from the corpus does not persist in the
    /// estate through its derived term text.
    ///
    /// Term ids are allocated explicitly as max(term_id)+n — deterministic,
    /// port-parallel, and independent of any driver's last-insert-rowid
    /// surface. The whole dictionary is loaded once (it is small by design)
    /// so the per-term work is in-memory; writes are one upsert per NEW or
    /// bit-changed dictionary row plus one payload upsert per term — no
    /// single bind scales with vocabulary.
    public func replaceTermPayloads(
        modelID: String,
        terms: [(term: String, vector: Data)],
        into rowStore: any RowStore
    ) async throws {
        let model = try Self.modelInt(for: modelID)
        let bit = Int64(1) << Int64(model)

        // Load the dictionary once: term → (term_id, models bitmask).
        var dict: [String: (id: Int64, models: Int64)] = [:]
        var maxID: Int64 = 0
        let dictRows = try await rowStore.query(
            table: "corpus_provider_term_dictionary",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        for row in dictRows {
            guard case let .int(id) = row["term_id"] ?? .null,
                  case let .text(term) = row["term"] ?? .null,
                  case let .int(models) = row["models"] ?? .null
            else { continue }
            dict[term] = (id: id, models: models)
            maxID = max(maxID, id)
        }

        // Replace this model's payload generation atomically with the caller's
        // row store (same delete-then-insert idiom as replaceVocab).
        _ = try await rowStore.delete(
            table: "corpus_provider_term_payload",
            where: .eq(Column(table: "corpus_provider_term_payload", name: "model_id"),
                       .int(Int64(model))))

        for entry in terms {
            let termID: Int64
            if let existing = dict[entry.term] {
                termID = existing.id
                if existing.models & bit == 0 {
                    _ = try await rowStore.upsert(
                        table: "corpus_provider_term_dictionary",
                        values: [
                            "term_id": .int(existing.id),
                            "term": .text(entry.term),
                            "models": .int(existing.models | bit)
                        ],
                        conflictColumns: ["term_id"])
                    dict[entry.term] = (id: existing.id, models: existing.models | bit)
                }
            } else {
                maxID += 1
                termID = maxID
                _ = try await rowStore.upsert(
                    table: "corpus_provider_term_dictionary",
                    values: [
                        "term_id": .int(termID),
                        "term": .text(entry.term),
                        "models": .int(bit)
                    ],
                    conflictColumns: ["term_id"])
                dict[entry.term] = (id: termID, models: bit)
            }
            _ = try await rowStore.upsert(
                table: "corpus_provider_term_payload",
                values: [
                    "model_id": .int(Int64(model)),
                    "term_id": .int(termID),
                    "vector": .blob(entry.vector)
                ],
                conflictColumns: ["model_id", "term_id"])
        }

        // Clear this model's bit from every dictionary entry whose term is absent
        // from the incoming set. The payload delete above removes payload rows for
        // dropped terms; this step ensures the dictionary also forgets them.
        //
        // A dictionary row carries the term text of the corpus content that introduced
        // it. Leaving the model's bit set after that content is deleted would mean the
        // content's tokens remain reachable through derived structure. The guarantee is
        // that deleted content is not reachable through any derived structure.
        //
        // The cleanup runs after the id-allocation loop. The maxID high-water mark is
        // already final, so no id allocated within this call is reassigned during cleanup.
        //
        // Legacy-estate note: an estate written by an earlier build may carry over-claimed
        // bits (model bit set with no corresponding payload row). The first write
        // for a given model repairs that model's bits across the dictionary. Bits belonging
        // to a model that never writes again remain set, keeping those rows alive —
        // conservative, because no row is deleted while any model might still reference it.
        // Ordered by term id so the emitted write sequence is a function of the
        // stored state alone — dictionary iteration order is not, and both ports
        // must be able to produce the same sequence for the same estate.
        let incomingTerms: Set<String> = Set(terms.map(\.term))
        let staleEntries = dict
            .filter { $0.value.models & bit != 0 && !incomingTerms.contains($0.key) }
            .sorted { $0.value.id < $1.value.id }
        for (term, entry) in staleEntries {
            let clearedModels = entry.models & ~bit
            if clearedModels == 0 {
                // No model claims this term any longer. Delete the row: the term text
                // belongs to content that is no longer in the corpus.
                // Term-id reuse is safe because models == 0
                // holds only when no payload row anywhere references this term_id.
                _ = try await rowStore.delete(
                    table: "corpus_provider_term_dictionary",
                    where: .eq(Column(table: "corpus_provider_term_dictionary", name: "term_id"),
                               .int(entry.id)))
            } else {
                // At least one other model still claims this term. Clear only this
                // model's bit, leaving the row for those other models.
                _ = try await rowStore.upsert(
                    table: "corpus_provider_term_dictionary",
                    values: [
                        "term_id": .int(entry.id),
                        "term": .text(term),
                        "models": .int(clearedModels)
                    ],
                    conflictColumns: ["term_id"])
            }
        }
    }
}
