// VectorStore+FindFarthestFloat.swift
// Float farthest-neighbour search.

import PersistenceKit

extension VectorStore {

    /// k-FARTHEST neighbours over the float32 vectors —
    /// the most DISSIMILAR rows first (anti-similarity retrieval). The "find things UNLIKE this" objective.
    ///
    /// Like `findNearestFloat`, this uses a lazy per-model index, modelID
    /// partition scope (spec I-4), the selected metric, and VectorMatch
    /// quantisation. It ranks by largest distance first. It
    /// is NOT a negated nearest-list; the farthest rows are not in the
    /// nearest top-K, so the index scans and orders by the opposite end via
    /// `FloatBruteForceIndex.searchFarthest`. No new distance math.
    ///
    /// Determinism: like `findNearestFloat`, the float lane is reproducible-
    /// within-config, NOT four-way bit-identical (SPEC B-13). Rank order
    /// is stable across languages on shared fixtures; raw cosine values are
    /// not asserted bit-identical.
    ///
    /// - Parameters:
    ///   - probe: the query's pooled float vector. Its dimension must match
    ///     the stored float vectors for `modelID`.
    ///   - modelID: restricts the scan to this model's partition.
    ///   - limit: maximum number of matches to return.
    /// - Returns: up to `limit` matches, FARTHEST (most dissimilar) first.
    ///   Empty if `limit` is non-positive, the probe is empty, or no float
    ///   rows exist for the model.
    ///
    /// Residency dispatch: `.diskBacked` always scans SQLite directly (no heap copy).
    /// `.ramResident` attempts to serve from a cached FloatBruteForceIndex via
    /// `_findFarthestFloatCached`. When the cache returns `nil` — because the
    /// resident-memory ledger refused the index, no rows exist, or a write or delete
    /// overtook the index build's table read (SPEC B-13h) — execution falls
    /// through to the same table-scan path that `.diskBacked` uses. The query always
    /// returns correct results; a refused index is a cache miss, not an error.
    /// Always uses FloatBruteForceIndex regardless of HNSW threshold — HNSW is a
    /// nearest-only structure and anti-similarity retrieval requires a full scan
    /// that provides no speed benefit over brute-force. See `_findFarthestFloatCached`.
    /// k-FARTHEST neighbours over the float32 vectors.
    ///
    /// Identical to `findNearestFloat` in every respect except it ranks by FARTHEST
    /// (the most dissimilar rows first — anti-similarity retrieval). HNSW is not used
    /// regardless of threshold: HNSW is nearest-only. Always delegates to
    /// `FloatBruteForceIndex.searchFarthest` (ramResident) or `_floatScanFromTable`
    /// in descending-distance order (diskBacked).
    ///
    /// - Parameters:
    ///   - probe: the query's pooled float vector.
    ///   - modelID: restricts the scan to this model's partition.
    ///   - limit: maximum number of matches to return.
    ///   - metric: the distance function. Defaults to `.cosine`. Both the
    ///     ramResident (FloatBruteForceIndex) and diskBacked (table-scan) paths
    ///     respect this parameter so the same metric is used for nearest and
    ///     farthest queries on the same request.
    public func findFarthestFloat(
        probe: [Float],
        modelID: String,
        limit: Int,
        metric: FloatMetric = .cosine
    ) async throws -> [VectorMatch] {
        guard limit > 0, !probe.isEmpty else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        if storage.configuration.residencyHint == .ramResident,
           let cached = try await _findFarthestFloatCached(probe: probe, modelID: modelID, limit: limit, metric: metric) {
            return cached
        }
        // Table-scan path: used for .diskBacked estates, after admission refusal,
        // and when no float rows exist for the model. The scan reads
        // serving-generation rows only and returns that generation, which every
        // match reports.
        let (servingGen, hits) = try await _floatScanFromTable(
            modelID: modelID, probe: probe, k: limit, direction: .farthest, metric: metric)
        return hits.map { hit in
            VectorMatch(
                itemID: hit.itemID,
                distance: VectorMatch.floatLaneDistance(hit.distance),
                modelID: modelID,
                generation: servingGen
            )
        }
    }

    /// Farthest float search via the cached FloatBruteForceIndex (ramResident path).
    ///
    /// Always uses FloatBruteForceIndex regardless of HNSW threshold. HNSW is a
    /// nearest-only graph; anti-similarity (farthest) retrieval requires a full scan
    /// over all live nodes and gains no speed benefit from the graph structure.
    /// Builds the index lazily on first call for a given modelID via
    /// `_buildFloatIndexIfAdmitted`, which charges `residentMemoryLedger` before
    /// it builds.
    ///
    /// Returns `nil` when the index was not admitted (ledger refused), when no
    /// float rows exist for the model, or when the build abandoned its install because
    /// a write or delete overtook its table read, or when the lane stamp no
    /// longer matches the serving selection (SPEC B-13h). A `nil`
    /// return signals the public caller to fall through to the table-scan path. One
    /// seam: the table-scan path lives only in `findFarthestFloat`, not duplicated here.
    private func _findFarthestFloatCached(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [VectorMatch]? {
        await _installNotifiedFloatRowsBeforeQuery()
        let servingGen = try await _servingGeneration(for: modelID)
        if floatIndices[modelID] != nil, floatIndexGenerations[modelID] != servingGen {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }
        if floatIndices[modelID] == nil {
            guard try await _buildFloatIndexIfAdmitted(modelID: modelID) != nil else {
                // Not admitted (ledger refused the charge), no rows, or the
                // build abandoned its install because a write or delete
                // overtook its table read (SPEC B-13h install guard).
                // nil signals the public caller to fall through to the table-scan path.
                return nil
            }
        }
        let current = servingGenerations[modelID] ?? servingGen
        guard let modelIndex = floatIndices[modelID], floatIndexGenerations[modelID] == current else { return nil }
        let probePayload = VectorPayload(floats: probe)
        let filter = MetadataFilter(modelID: modelID)
        // Pass the caller-selected float metric. DenseMetric.float(_) wraps FloatMetric
        // for the FloatBruteForceIndex.searchFarthest API. Default is .cosine.
        let hits = try await modelIndex.searchFarthest(probe: probePayload, metric: .float(metric), k: limit, filter: filter)
        return hits.map { hit in
            VectorMatch(
                itemID: hit.key.itemID,
                distance: VectorMatch.floatLaneDistance(hit.floatDistance ?? 1.0),
                modelID: hit.key.modelID,
                generation: current
            )
        }
    }
}
