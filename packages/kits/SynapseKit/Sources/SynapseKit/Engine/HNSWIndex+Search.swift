import Foundation

extension HNSWIndex {
    // MARK: - Search

    /// Find the k approximate nearest neighbours (cosine metric).
    ///
    /// Traverses the layered graph from the top layer to layer 0, collecting
    /// `efSearch` candidates at layer 0 via greedy best-first. Filters to
    /// `modelID` and returns the top k.
    ///
    /// Distance convention: `VectorMatch.floatLaneDistance(cosineDistance)` —
    /// the cosine distance × 10_000, rounded, saturating to the Int32 range with
    /// NaN → 0, the same VectorMatch.distance the exact float index returns in
    /// VectorStore._findNearestFloatCached.
    ///
    /// - Parameters:
    ///   - probe: float32 query vector. Must match the index's dimensionality.
    ///   - modelID: model partition to search (only nodes with this modelID returned).
    ///   - k: number of nearest neighbours to return.
    /// - Returns: up to k VectorMatch values, sorted by distance ascending.
    /// - Throws: SynapseKitError.invalidPayload if probe dimension mismatches.
    public func search(probe: [Float], modelID: String, k: Int) throws -> [VectorMatch] {
        guard liveCount > 0, k > 0 else { return [] }
        guard let ep = entryPoint else { return [] }

        if let vs = vectorStride, probe.count * 4 != vs {
            throw SynapseKitError.invalidPayload(
                "HNSWIndex.search: probe has \(probe.count) floats; expected \(vs / 4)"
            )
        }

        var curEP = ep
        let probeNorm = hnswVectorNorm(probe)
        // Upper layers: single-candidate greedy descent to the layer-0 entry point.
        if maxLayer > 0 {
            for lc in (1 ... maxLayer).reversed() {
                let cands = searchLayer(
                    probe: probe, probeNorm: probeNorm, entryPts: [curEP], ef: 1, layer: lc
                )
                if let nearest = cands.first { curEP = nearest.idx }
            }
        }

        // Layer 0: collect efSearch candidates.
        let cands = searchLayer(
            probe: probe, probeNorm: probeNorm, entryPts: [curEP], ef: hnswEfSearch, layer: 0
        )

        // Filter to modelID, take top k, convert distances.
        // Carry the graph's generation in every returned VectorMatch so callers
        // (VectorStore._findNearestFloatCached) can verify generation parity.
        // The generation never changes while the graph is resident, so one read here is correct.
        let graphGeneration = _generation
        return cands
            .filter { nodes[Int($0.idx)].modelID == modelID }
            .prefix(k)
            .map { c in
                let node = nodes[Int(c.idx)]
                let dist = VectorMatch.floatLaneDistance(c.dist)
                return VectorMatch(itemID: node.itemID, distance: dist, modelID: node.modelID, generation: graphGeneration)
            }
    }
}
