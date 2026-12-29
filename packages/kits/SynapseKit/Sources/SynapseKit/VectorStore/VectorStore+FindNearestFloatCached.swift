// VectorStore+FindNearestFloatCached.swift
// Float nearest-neighbour search over the resident float lane.

extension VectorStore {

    /// Float NN search via the cached FloatBruteForceIndex (ramResident path).
    ///
    /// Builds the FloatBruteForceIndex lazily on first call for a given modelID via
    /// `_buildFloatIndexIfAdmitted`, which charges `residentMemoryLedger` before
    /// it builds. At/above `hnswThreshold` live float vectors, queries use the
    /// resident HNSW graph or load persisted topology with missing serving-generation
    /// rows inserted (SPEC B-13h). The graph is never built inline on the query path.
    /// Without persisted topology or below the threshold, the exact FloatBruteForceIndex
    /// is used (O(N) scan).
    ///
    /// Returns `nil` when the index was not admitted (ledger refused), when no
    /// float rows exist for the model, or when the build abandoned its install because
    /// a write or delete overtook its table read, or when the lane stamp no
    /// longer matches the serving selection (SPEC B-13h). A `nil`
    /// return signals the public caller to fall through to the table-scan path, which
    /// returns correct results. One seam: the table-scan path lives only in
    /// `findNearestFloat`, not duplicated here.
    ///
    /// Farthest queries always use FloatBruteForceIndex regardless of threshold —
    /// HNSW is a nearest-only structure. See `_findFarthestFloatCached`.
    func _findNearestFloatCached(probe: [Float], modelID: String, limit: Int, metric: FloatMetric = .cosine) async throws -> [VectorMatch]? {
        await _installNotifiedFloatRowsBeforeQuery()
        let servingGen = try await _servingGeneration(for: modelID)
        if floatIndices[modelID] != nil, floatIndexGenerations[modelID] != servingGen {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }

        // Build FloatBruteForceIndex lazily on first access for this modelID, subject
        // to a charge on the resident-memory ledger. The brute-force index
        // is always built (when admitted); farthest queries depend on it even when HNSW
        // is active for nearest queries.
        if floatIndices[modelID] == nil {
            guard try await _buildFloatIndexIfAdmitted(modelID: modelID) != nil else {
                // Not admitted (ledger refused the charge), no rows, or the
                // build abandoned its install because a write or delete
                // overtook its table read (SPEC B-13h install guard).
                // nil signals the public caller to fall through to the table-scan path.
                return nil
            }
        }

        // Route to HNSW when the live float count reaches the crossover threshold.
        // Below the threshold the exact scan avoids HNSW graph construction
        // and pointer-chasing overhead.
        // The graph is built on cosine distance and its search walks cosine
        // neighbourhoods, so it answers COSINE requests only: an L2 or dot
        // request takes the exact index below, which scores the requested
        // metric, whatever the row count (SPEC B-13d).
        let liveCount = liveFloatCounts[modelID] ?? 0
        if liveCount >= hnswThreshold && metric == .cosine {
            // Serve from the in-memory graph if already loaded or built.
            // If not, attempt to load from the persisted hnsw_graph table.
            // The load admits serving-generation table rows missing from the
            // persisted topology (SPEC B-13h), without an inline bulk build.
            // With no persisted topology, _loadHNSWGraphIfPresent leaves
            // hnswIndices unchanged: the exact index answers until a swap of
            // the model builds a first graph.
            if hnswIndices[modelID] == nil {
                try await _loadHNSWGraphIfPresent(for: modelID)
            }
            // Capture the graph and its generation without suspension: loading
            // or building the exact index may have moved the cached selection.
            let current = servingGenerations[modelID] ?? servingGen
            if let hnswIndex = hnswIndices[modelID] {
                if hnswLaneGenerations[modelID] == current {
                    // Search tags hits with this graph's generation, which is
                    // fixed at build/load and equals the captured lane stamp.
                    let results = try await hnswIndex.search(probe: probe, modelID: modelID, k: limit)
                    lastServedGraphGen[modelID] = current
                    return results
                }
                // A stale graph falls through to the checked exact lane.
                hnswIndices.removeValue(forKey: modelID)
            }
            // No resident graph (none persisted, or stale graph just discarded)
            // — fall through to exact scan.
        }

        // Capture the exact index with its stamp after the last suspension.
        // A moved selection falls back to the public caller's table scan.
        let current = servingGenerations[modelID] ?? servingGen
        guard let modelIndex = floatIndices[modelID], floatIndexGenerations[modelID] == current else { return nil }
        let probePayload = VectorPayload(floats: probe)
        let filter = MetadataFilter(modelID: modelID)
        // Pass the caller-selected float metric. DenseMetric.float(_) wraps FloatMetric
        // for the FloatBruteForceIndex.search API. Default is .cosine.
        let hits = try await modelIndex.search(probe: probePayload, metric: .float(metric), k: limit, filter: filter)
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
