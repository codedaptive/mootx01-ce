// VectorStore+FindNearestFloat.swift
// Float nearest-neighbour search entry points.

import PersistenceKit

extension VectorStore {

    /// k-nearest neighbours over float32 vectors using the requested metric.
    /// Default cosine distance is scale-invariant and can distinguish answer
    /// and question-echo embeddings whose differences the SimHash-Hamming
    /// projection loses.
    ///
    /// The ram-resident path builds and caches an exact FloatBruteForceIndex
    /// when admitted. At the HNSW threshold, a resident graph can answer cosine
    /// queries approximately; L2 and dot use the exact index (SPEC B-13d).
    /// Disk-backed queries and cache misses scan the model partition in the table.
    /// Cache misses include admission refusal and a write or delete overtaking
    /// the index build (SPEC B-13h).
    ///
    /// Exact results are sorted by distance ascending, with equal distances
    /// ordered by vecHash then full key. Float results are reproducible within
    /// a configuration, not four-way bit-identical (SPEC B-13).
    ///
    /// - Parameters:
    ///   - probe: Query vector; its dimension must match stored vectors.
    ///   - modelID: Restricts the search to this model's partition.
    ///   - limit: Maximum number of matches.
    ///   - metric: Distance function, defaulting to cosine.
    /// - Returns: Up to `limit` matches, nearest first. Empty if `limit` is
    ///   non-positive, the probe is empty, or no float rows exist.
    public func findNearestFloat(
        probe: [Float],
        modelID: String,
        limit: Int,
        metric: FloatMetric = .cosine
    ) async throws -> [VectorMatch] {
        guard limit > 0, !probe.isEmpty else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        if storage.configuration.residencyHint == .ramResident,
           let cached = try await _findNearestFloatCached(probe: probe, modelID: modelID, limit: limit, metric: metric) {
            return cached
        }
        // Table-scan path: used for .diskBacked estates, after admission refusal,
        // and when no float rows exist for the model. The scan reads
        // serving-generation rows only and returns that generation, which every
        // match reports.
        let (servingGen, hits) = try await _floatScanFromTable(
            modelID: modelID, probe: probe, k: limit, direction: .nearest, metric: metric)
        return hits.map { hit in
            VectorMatch(
                itemID: hit.itemID,
                distance: VectorMatch.floatLaneDistance(hit.distance),
                modelID: modelID,
                generation: servingGen
            )
        }
    }

    /// Exact nearest-float query with admission applied before distance scoring
    /// and top-k. Uses the existing serving-generation scan: an unfiltered HNSW
    /// or resident top-k cannot be filtered afterwards without starving a scope.
    /// The predicate sees item keys; canonical source mapping belongs to callers.
    public func findNearestFloat(
        probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine,
        acceptingItemID: @escaping @Sendable (String) -> Bool
    ) async throws -> [VectorMatch] {
        guard limit > 0, !probe.isEmpty else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let (servingGen, hits) = try await _floatScanFromTable(
            modelID: modelID, probe: probe, k: limit, direction: .nearest,
            metric: metric, acceptingItemID: acceptingItemID)
        return hits.map { hit in
            VectorMatch(itemID: hit.itemID,
                        distance: VectorMatch.floatLaneDistance(hit.distance),
                        modelID: modelID, generation: servingGen)
        }
    }
}
