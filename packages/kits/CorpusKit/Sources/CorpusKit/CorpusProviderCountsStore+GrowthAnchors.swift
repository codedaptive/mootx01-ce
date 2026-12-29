// CorpusProviderCountsStore+GrowthAnchors.swift
// Reads and updates the doc/vocab growth anchors. The read fetches the full row but does not decode
// the counts blob; the update writes only the anchor columns.

import PersistenceKit

extension CorpusProviderCountsStore {

    /// Read the growth anchors (doc/vocab counts) for a provider key. The query
    /// selects the full row (no column list) and the code reads only `doc_count`
    /// and `vocab_size` from it; the counts blob is not deserialized. This is a
    /// persisted-row read.
    public func growthAnchor(modelID: String, modelVersion: String) async throws -> CountsGrowthAnchor? {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_counts",
            where: .and([
                .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_counts", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first,
              case let .int(docCount) = row["doc_count"] ?? .null,
              case let .int(vocabSize) = row["vocab_size"] ?? .null else { return nil }
        return CountsGrowthAnchor(documentCount: Int(docCount), vocabSize: Int(vocabSize))
    }

    /// Persist the maintained-count anchors (document count + vocabulary) on
    /// the provider's counts row WITHOUT rewriting the base blob. Committed in
    /// the SAME transaction as the reference mutation they reflect, so the
    /// governor's threshold decision is restart-deterministic. Returns false
    /// when the generation has no counts row yet (bootstrap edge).
    public func updateAnchors(
        modelID: String, modelVersion: String,
        documentCount: Int, vocabSize: Int,
        into rowStore: any RowStore
    ) async throws -> Bool {
        let updated = try await rowStore.update(
            table: "corpus_provider_counts",
            values: [
                "doc_count": .int(Int64(documentCount)),
                "vocab_size": .int(Int64(vocabSize)),
            ],
            where: .and([
                .eq(Column(table: "corpus_provider_counts", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_counts", name: "model_version"),
                    .text(modelVersion)),
            ]))
        return updated > 0
    }
}
