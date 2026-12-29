// VectorStore+ServingBinaryCountMatches.swift
// The live-count check of a sidecar against the committed table.

import PersistenceKit

extension VectorStore {

    /// Compares `liveCount`, the sidecar's live slots, with the binary rows at
    /// their model's serving generation, the predicate a rebuild from the
    /// table reads.
    ///
    /// The COUNT includes undecodable rows, so it is an upper bound on the rows
    /// the rebuild keeps. At or below `liveCount` the COUNT alone decides
    /// (true when equal), without reading a row. Above `liveCount` the rows
    /// that `storedVector(from:)` decodes, the decode
    /// `CommittedResidentSnapshot.records` keeps (SPEC B-3a), are counted and
    /// compared.
    ///
    /// At equality an undecodable row is not detected: a stale sidecar whose
    /// live count equals decodable plus undecodable rows is accepted, the bound
    /// the COUNT-only warm path accepts.
    static func _servingBinaryCountMatches(
        liveCount: Int, selection: GenerationStamp, in rows: any RowStore
    ) async throws -> Bool {
        let predicate = StoragePredicate.and([
            .eq(Column(table: "vectors", name: "kind"), .int(0)), _servingPredicate(selection)
        ])
        let stored = try await rows.count(table: "vectors", where: predicate)
        guard stored > liveCount else { return stored == liveCount }
        // Every column storedVector(from:) and decodePayload(from:) read.
        let candidates = try await rows.query(
            table: "vectors", where: predicate, orderBy: [], limit: nil, offset: nil,
            columns: ["id", "item_id", "vector_index", "model_id", "model_version", "filed_at",
                      "generation", "kind", "dim", "payload", "scale"])
        return candidates.count { storedVector(from: $0) != nil } == liveCount
    }
}
