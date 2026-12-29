// CorpusProviderCoverageStore+Reads.swift
// Reads coverage by model and basis digest, or by content ID.

import PersistenceKit

extension CorpusProviderCoverageStore {

    /// Content IDs covered by `modelID` under EXACTLY `basisDigest`.
    /// Rows under a different digest are stale coverage and excluded, so
    /// the caller's missing-set arithmetic re-covers them.
    public func coveredContentIDs(
        modelID: String, basisDigest: String
    ) async throws -> Set<CorpusContentID> {
        try await coveredContentIDs(modelID: modelID, basisDigest: basisDigest, from: storage.rowStore)
    }

    /// Read coverage for the exact model and basis digest through the caller's row store.
    func coveredContentIDs(
        modelID: String, basisDigest: String, from rowStore: any RowStore
    ) async throws -> Set<CorpusContentID> {
        let rows = try await rowStore.query(
            table: "corpus_provider_coverage",
            where: .eq(Column(table: "corpus_provider_coverage", name: "model_id"),
                       .text(modelID)),
            orderBy: [], limit: nil, offset: nil)
        var out: Set<CorpusContentID> = []
        out.reserveCapacity(rows.count)
        for row in rows {
            guard case let .text(id)? = row["content_id"],
                  case let .text(digest)? = row["basis_digest"],
                  digest == basisDigest else { continue }
            out.insert(id)
        }
        return out
    }

    /// Count of content IDs covered by `modelID` under `basisDigest` —
    /// the verification-gate figure.
    public func coveredCount(modelID: String, basisDigest: String) async throws -> Int {
        try await coveredCount(modelID: modelID, basisDigest: basisDigest, from: storage.rowStore)
    }

    /// Count the exact model-and-basis coverage set read through the caller's row store.
    func coveredCount(
        modelID: String, basisDigest: String, from rowStore: any RowStore
    ) async throws -> Int {
        try await coveredContentIDs(modelID: modelID, basisDigest: basisDigest, from: rowStore).count
    }

    /// This content's coverage rows (modelID → basisDigest).
    public func coverage(for contentID: CorpusContentID) async throws -> [String: String] {
        try await coverage(for: contentID, from: storage.rowStore)
    }

    /// Read one content ID's model-to-basis coverage through the caller's row store.
    func coverage(
        for contentID: CorpusContentID, from rowStore: any RowStore
    ) async throws -> [String: String] {
        let rows = try await rowStore.query(
            table: "corpus_provider_coverage",
            where: .eq(Column(table: "corpus_provider_coverage", name: "content_id"),
                       .text(contentID)),
            orderBy: [], limit: nil, offset: nil)
        var out: [String: String] = [:]
        for row in rows {
            guard case let .text(model)? = row["model_id"],
                  case let .text(digest)? = row["basis_digest"] else { continue }
            out[model] = digest
        }
        return out
    }
}
