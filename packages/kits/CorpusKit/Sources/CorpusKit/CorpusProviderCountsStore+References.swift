// CorpusProviderCountsStore+References.swift
// Writes and reads the reference-only counts records.

import Foundation
import PersistenceKit

extension CorpusProviderCountsStore {

    /// Append an idempotent reference delta through a caller-owned transaction.
    /// The row deliberately contains no canonical text or token inventory.
    public func upsertReference(
        _ row: PersistedCountsReference, into rowStore: any RowStore
    ) async throws {
        _ = try await rowStore.upsert(
            table: "corpus_provider_count_references",
            values: [
                "model_id": .text(row.modelID),
                "model_version": .text(row.modelVersion),
                "content_id": .text(row.contentID),
                "revision": .int(row.revision),
                "digest": .text(row.digest),
                "updated_at": .timestamp(row.updatedAt),
                "ext": Self.referenceExt(for: row).map(TypedValue.json) ?? .null
            ],
            conflictColumns: ["model_id", "model_version", "content_id"]
        )
    }

    /// The pending reference for one canonical identity, if any. The digest
    /// distinguishes an idempotent re-admission from a revision.
    public func referenceFor(
        modelID: String, modelVersion: String, contentID: String
    ) async throws -> PersistedCountsReference? {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_count_references",
            where: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion)),
                .eq(Column(table: "corpus_provider_count_references", name: "content_id"),
                    .text(contentID)),
            ]),
            orderBy: [], limit: 1, offset: nil)
        return rows.first.flatMap(Self.decodeReference)
    }

    /// Batch-fetch pending references for a set of canonical identities within
    /// one provider generation. Issues `WHERE content_id IN (...)` queries of at
    /// most `InList.chunkSize` ids each (a drain batch can hold more ids than
    /// SQLite binds in one statement) rather than N individual `referenceFor`
    /// calls — the I/O reduction that `commitQueueBatch` needs for large drain
    /// passes.
    ///
    /// Returns a dictionary keyed by contentID. Missing entries (content IDs with
    /// no existing reference) are absent from the dictionary, matching the
    /// semantics of `referenceFor` returning `nil`.
    ///
    /// - Parameters:
    ///   - modelID: Provider model identifier.
    ///   - modelVersion: Provider model version.
    ///   - contentIDs: The set of content IDs to fetch. Empty → empty dictionary.
    public func referencesFor(
        modelID: String, modelVersion: String, contentIDs: [String]
    ) async throws -> [String: PersistedCountsReference] {
        guard !contentIDs.isEmpty else { return [:] }
        // Distinct ids: `queryIn` requires them, and a repeated id would
        // otherwise return its row once per chunk it lands in.
        var seen = Set<String>()
        let distinctIDs = contentIDs.filter { seen.insert($0).inserted }
        let rows = try await storage.rowStore.queryIn(
            table: "corpus_provider_count_references",
            column: Column(table: "corpus_provider_count_references", name: "content_id"),
            values: distinctIDs.map { .text($0) },
            extra: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion)),
            ]))
        var result: [String: PersistedCountsReference] = [:]
        for row in rows {
            if let ref = Self.decodeReference(row) {
                result[ref.contentID] = ref
            }
        }
        return result
    }

    /// Whether this provider generation already carries a pending delta for a
    /// canonical identity. The serialized queue batch uses this to keep a
    /// remove/re-add idempotent in memory as well as on disk.
    public func hasReference(
        modelID: String, modelVersion: String, contentID: String
    ) async throws -> Bool {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_count_references",
            where: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion)),
                .eq(Column(table: "corpus_provider_count_references", name: "content_id"),
                    .text(contentID)),
            ]),
            orderBy: [], limit: 1, offset: nil)
        return !rows.isEmpty
    }

    /// Load deterministic reference deltas for one exact provider generation.
    public func references(modelID: String, modelVersion: String) async throws
        -> [PersistedCountsReference]
    {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_count_references",
            where: .and([
                .eq(Column(table: "corpus_provider_count_references", name: "model_id"),
                    .text(modelID)),
                .eq(Column(table: "corpus_provider_count_references", name: "model_version"),
                    .text(modelVersion))
            ]),
            orderBy: [], limit: nil, offset: nil)
        return rows.compactMap(Self.decodeReference).sorted {
            ($0.contentID, $0.revision, $0.digest) < ($1.contentID, $1.revision, $1.digest)
        }
    }
}
