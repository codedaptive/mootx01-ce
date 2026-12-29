// VectorStore+FloatTableScan.swift
// The float table-scan fallback.

extension VectorStore {

    /// Float NN search over the `vectors` table without a resident index. The
    /// rows are read in pages of `item_id`-ordered keyset queries
    /// (`floatScanPageRows` rows each, from a byte budget) and every row is
    /// scored straight from its payload bytes (`floatScanDistance`): no
    /// `[Float]` is decoded per candidate and no key is built per candidate. A
    /// bounded `FloatScanTopK` keeps the `k` best, so peak heap is one page
    /// plus the `k` retained ids, not the table. What remains per row is the
    /// storage layer's own row bookkeeping: `RowStore.query` hands back each
    /// page as `StorageRow`s (PersistenceKit). No ResidentVectorArray and no
    /// FloatBruteForceIndex are built.
    ///
    /// Equal distances are ordered by (vecHash ASC, itemID ASC, vectorIndex
    /// ASC), the engine order the resident float index applies (SPEC B-13), so
    /// the scan and the index return the same list.
    ///
    /// A scan is several queries, so a publish flip can land between two
    /// pages. The serving generation is read before the scan and again after
    /// it; when it moved the scan runs again under the new generation
    /// (`kFloatScanGenerationAttempts` tries), and a generation that never
    /// settles is `storeUnavailable` rather than a ranking over two
    /// generations.
    ///
    /// All three metrics are computed inline, each lower-is-better:
    ///
    ///   - cosine: 1 − cos(a,b). Scale-invariant; the default.
    ///   - l2: Euclidean distance √Σ(aᵢ−bᵢ)². Magnitude-sensitive.
    ///   - dot: −Σ(aᵢbᵢ). Lower value = higher dot product = "closer".
    ///
    /// `acceptingItemID`, when given, drops every row of a rejected item before
    /// it is scored.
    ///
    /// Returns the serving generation the scan settled on, which every match
    /// reports, and the top-k (or bottom-k for farthest) matches best first.
    func _floatScanFromTable(
        modelID: String,
        probe: [Float],
        k: Int,
        direction: FloatSearchDirection,
        metric: FloatMetric = .cosine,
        acceptingItemID: (@Sendable (String) -> Bool)? = nil
    ) async throws -> (servingGeneration: Int64, matches: [(distance: Float, itemID: String)]) {
        // _servingGeneration is registry-aware, so the scan is scoped to the
        // serving generation even on a fresh process reopen where the cache
        // is empty. Shadow rows (generation != serving) are never mixed in:
        // this is the DEFAULT diskBacked float query path and the
        // crash-window exact lane.
        let settled = try await scanUnderStableServingGeneration(
            maxAttempts: kFloatScanGenerationAttempts,
            currentGeneration: { try await self._servingGeneration(for: modelID) },
            scan: { generation in
                try await self._scanFloatPages(
                    modelID: modelID, generation: generation, probe: probe, k: k,
                    nearest: direction == .nearest, metric: metric,
                    acceptingItemID: acceptingItemID)
            })
        guard let settled else {
            throw SynapseKitError.storeUnavailable(
                "the serving generation of model \(modelID) kept changing during a float table scan")
        }
        return (servingGeneration: settled.generation, matches: settled.result)
    }

    /// Test seam: force the float table scan to `rows` rows per page. Zero
    /// restores the byte-budget default.
    func setFloatScanPageRowsForTesting(_ rows: Int) {
        floatScanPageRowsOverride = rows
    }

    enum FloatSearchDirection { case nearest, farthest }
}
