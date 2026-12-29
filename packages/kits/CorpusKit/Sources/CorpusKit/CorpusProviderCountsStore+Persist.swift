// CorpusProviderCountsStore+Persist.swift
// Writes the counts row and routes a provider's counts to term rows or one blob.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    /// Insert or replace the counts row for a provider key.
    ///
    /// Keyed by the composite primary key (model_id, model_version): an
    /// incremental update replaces the prior counts in place rather than
    /// accumulating rows. `updatedAt` is the caller's `now` (determinism).
    public func upsert(_ row: PersistedCounts) async throws {
        try await upsert(row, into: storage.rowStore)
    }

    /// Transaction-scoped variant: write through the CALLER's row store so
    /// the counts row commits atomically with its basis row.
    public func upsert(_ row: PersistedCounts, into rowStore: any RowStore) async throws {
        let values: [String: TypedValue] = [
            "model_id": .text(row.modelID),
            "model_version": .text(row.modelVersion),
            "counts": .blob(row.counts),
            "doc_count": .int(Int64(row.documentCount)),
            "vocab_size": .int(Int64(row.vocabSize)),
            "updated_at": .timestamp(row.updatedAt)
        ]
        _ = try await rowStore.upsert(
            table: "corpus_provider_counts",
            values: values,
            conflictColumns: ["model_id", "model_version"]
        )
    }

    // MARK: - Provider-aware persist

    /// Persist `provider`'s maintained counts, splitting them into term rows
    /// when the provider supports it and writing one blob when it does not.
    ///
    /// This is the ONLY place that decides between the two layouts. The three
    /// write paths (training commit, batch-boundary persist, and maintained-
    /// counts persist) all route through it, because a provider that is
    /// term-split on one path and blob-written on another would leave the two
    /// representations disagreeing about the same provider key — and the read
    /// side prefers term rows, so the blob write would silently lose.
    public func persistCounts(
        provider: any TrainableEmbeddingBasis,
        modelID: String,
        modelVersion: String,
        documentCount: Int,
        vocabSize: Int,
        updatedAt: Date,
        into rowStore: any RowStore,
        clearsInvalidation: Bool = false
    ) async throws {
        // Sentinel-preserving flush guard. The upgrade step writes the invalidation sentinel (an
        // empty blob) to mean "counts invalidated, rebuild from zero". Only a full-corpus retrain
        // (clearsInvalidation) may replace it. Any other flush leaves a stored sentinel in place,
        // so the next restore returns false and the caller routes to the full-corpus retrain.
        //
        // The discriminator is the write path, not the accumulator's size. A flush from an
        // accumulator that has taken one ingest term would otherwise publish a valid partial
        // blob over the sentinel, and the population guard could then publish a basis trained
        // only on post-migration content. clearsInvalidation defaults to false, so a new call
        // site preserves the sentinel (which costs a rebuild) rather than dropping it (which
        // costs recall).
        if !clearsInvalidation,
           let existing = try await load(modelID: modelID, modelVersion: modelVersion, from: rowStore),
           Self.isInvalidatedCounts(existing.counts) {
            // The stored row still carries the invalidation sentinel and this is
            // not the retrain that earns the right to replace it. Leave it: the
            // next restore returns false and routes to the full corpus retrain
            // the migration queued.
            return
        }
        if let decomposed = provider.decomposeCounts() {
            // `header` is a complete, decodable counts blob carrying an empty
            // map, so the column stays NOT NULL and a reader that ignores term
            // rows still succeeds.
            try await upsert(
                PersistedCounts(
                    modelID: modelID,
                    modelVersion: modelVersion,
                    counts: decomposed.header,
                    documentCount: documentCount,
                    vocabSize: vocabSize,
                    updatedAt: updatedAt),
                into: rowStore)
            // v4: replace the integer-keyed term pair for this model.
            // Current persists do not access the v3 vocabulary table.
            try await replaceTermPayloads(
                modelID: modelID, terms: decomposed.terms, into: rowStore)
        } else {
            try await upsert(
                PersistedCounts(
                    modelID: modelID,
                    modelVersion: modelVersion,
                    counts: provider.serializeCounts(),
                    documentCount: documentCount,
                    vocabSize: vocabSize,
                    updatedAt: updatedAt),
                into: rowStore)
            // A provider can stop decomposing (or a key can be reused by a
            // provider that never did). Clear this model's v4 term payloads;
            // current persists do not access the v3 vocabulary table.
            try await deleteTermPayloads(modelID: modelID, into: rowStore)
        }
    }
}
