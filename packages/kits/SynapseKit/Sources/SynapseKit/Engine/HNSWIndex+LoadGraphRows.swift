// Over 150 lines: one function body (loadFromGraphRows, 173 lines); splitting it would
// change logic.

import Foundation

extension HNSWIndex {
    /// Restore the graph topology from persisted rows plus float vector bytes.
    ///
    /// Reconstructs `nodes`, `nodeIndex`, `entryPoint`, and `maxLayer` from
    /// `rows` (the `hnsw_graph` table dump) and `nodeBytes` (float32 payloads
    /// from the `vectors` table, keyed by nodeIdx). The RNG state is reset
    /// to the default seed (42); the loaded graph is already built — no
    /// level-assignment RNG is needed until the next incremental insert.
    ///
    /// Loading is O(n × L) where n = node count, L = average layer count —
    /// far cheaper than the O(n × L × efConstruction) insert-rebuild path.
    ///
    /// - Parameters:
    ///   - rows: All `GraphRow` values for one modelID partition, in any order.
    ///     Rows for the same nodeIdx must share the same nodeID.
    ///   - nodeBytes: Mapping from nodeIdx (Int32) to (itemID, IEEE-754 LE float32 bytes).
    ///     Nodes missing from this map receive a placeholder tombstone that
    ///     preserves compact addressing — a bare skip would shift every later
    ///     node's index and mis-wire neighbour edges. The tombstone
    ///     is excluded from search; the next rebuild corrects topology.
    ///   - modelID: The modelID partition this graph serves. Stored on each
    ///     reconstructed node so `search(probe:modelID:k:)` can filter by
    ///     partition membership — search performs `nodes[i].modelID == modelID`
    ///     and silently returns [] if the modelID is empty (the pre-load default).
    ///   - expectedGeneration: The serving_generation value VectorStore fetched
    ///     from the registry. Only rows whose `row.generation == expectedGeneration`
    ///     are loaded; rows of any other generation are dropped and the matching
    ///     subset is loaded. When no row matches, this instance is left EMPTY
    ///     (state is reset before the generation filter runs) so the query path
    ///     falls back to exact scan.
    ///     On a successful load, `self.generation` is set to this value.
    public func loadFromGraphRows(
        _ rows: [GraphRow],
        nodeBytes: [Int32: (itemID: String, bytes: [UInt8])],
        modelID: String,
        expectedGeneration: Int64
    ) {
        // Reset all state before loading: any early return (empty rows, a retired
        // generation, a Phase-0 reject, or an all-tombstone result) yields a clean
        // empty index rather than a stale entryPoint from a previous load.
        nodes.removeAll(keepingCapacity: false)
        nodeIndex.removeAll(keepingCapacity: false)
        entryPoint = nil
        maxLayer = 0
        vectorStride = nil
        vectors.removeAll(keepingCapacity: false)
        norms.removeAll(keepingCapacity: false)

        // Drop rows that belong to any other generation. The reset above has
        // already emptied this instance, so when no row matches, hasGraph stays
        // false and the query path falls back to exact scan rather than serving
        // stale topology.
        let matchingRows = rows.filter { $0.generation == expectedGeneration }
        guard !matchingRows.isEmpty else { return }
        let rows = matchingRows

        // Phase 0: validate every row BEFORE any allocation is sized from row
        // data. Persisted graph rows are UNTRUSTED input:
        // `layer` drives `count: maxLayer + 1` allocations and `neighboursBlob`
        // drives the decoded array size, so both must be bounded before reaching
        // the allocation phases. One invalid row rejects the WHOLE persisted
        // graph — the index stays empty (hasGraph → false) and the caller
        // falls back to exact scan until the next rebuild — rather than
        // reconstructing a partial topology from corrupt state. The checks are
        // nodeIdx >= 0, 0 <= layer <= hnswMaxPersistedLayer and the blob length.
        // A negative layer would index the node's per-layer neighbour array out
        // of bounds, so it is rejected here as well as by VectorStore's row
        // decode: this method is public and takes rows from any caller.
        for row in rows {
            let blobLen = row.neighboursBlob.count
            guard row.nodeIdx >= 0,
                  row.layer >= 0,
                  row.layer <= hnswMaxPersistedLayer,
                  blobLen % 4 == 0,
                  blobLen <= hnswM0 * 4 else {
                return
            }
        }

        // Sort rows by nodeIdx then layer so we can rebuild in order.
        let sorted = rows.sorted {
            $0.nodeIdx != $1.nodeIdx ? $0.nodeIdx < $1.nodeIdx : $0.layer < $1.layer
        }

        // Build a compact index: old nodeIdx → new array position.
        // nodeIdx values may be non-contiguous if tombstones were excluded
        // during the persist pass; map them to a fresh compact index. The
        // graph topology depends on relative indices; absolute values are
        // internal to each instance.
        var oldToNew: [Int32: Int] = [:]
        var newToOld: [Int] = []  // new position → original nodeIdx
        for row in sorted {
            if oldToNew[row.nodeIdx] == nil {
                oldToNew[row.nodeIdx] = newToOld.count
                newToOld.append(Int(row.nodeIdx))
            }
        }

        let totalNodes = newToOld.count
        var maxLayerSeen = 0
        var layerNeighbours: [[Int: [Int32]]] = Array(repeating: [:], count: totalNodes)

        for row in sorted {
            guard let newIdx = oldToNew[row.nodeIdx] else { continue }
            if row.layer > maxLayerSeen { maxLayerSeen = row.layer }
            let rawNeighbours = row.decodeNeighbours()
            // Remap neighbour indices from the old dense space to the new space.
            let remapped = rawNeighbours.compactMap { oldN -> Int32? in
                guard let newN = oldToNew[oldN] else { return nil }
                return Int32(newN)
            }
            layerNeighbours[newIdx][row.layer] = remapped
        }

        // Reconstruct the node array in new-index order.
        // nodes and nodeIndex were cleared by the reset at the top of this method.
        nodes.reserveCapacity(totalNodes)

        // Stride comes from the first LIVE node in new-index order. A deleted
        // node at compact index 0 has no bytes and would set the stride to 0,
        // causing search() to throw invalidPayload, so the stride is taken from
        // the first node that has bytes. Every node gets a `dim`-float slot in
        // the flat vector array; a node whose bytes do not decode to exactly
        // `dim` floats (a placeholder, or a stride mismatch) gets zeros and
        // hnswNoVectorNorm, so it scores the 1.0 fallback.
        let stride = (0..<totalNodes).lazy
            .compactMap { nodeBytes[Int32(newToOld[$0])]?.bytes.count }
            .first
        let d = (stride ?? 0) / 4
        vectors.reserveCapacity(totalNodes * d)
        norms.reserveCapacity(totalNodes)

        for newIdx in 0..<totalNodes {
            let originalIdx = Int32(newToOld[newIdx])
            let layerMap    = layerNeighbours[newIdx]
            let topLayer    = layerMap.keys.max() ?? 0
            var nodeNeighbours = [[Int32]](repeating: [], count: topLayer + 1)
            for (l, nbrs) in layerMap {
                nodeNeighbours[l] = nbrs
            }
            if let (itemID, bytes) = nodeBytes[originalIdx] {
                // Live node: vector bytes present.
                nodes.append(Node(
                    itemID:      itemID,
                    modelID:     modelID,  // partition-scoped; needed by search filter
                    vecHash:     fnv1a64(bytes),
                    neighbours:  nodeNeighbours
                ))
                if bytes.count == d * 4 {
                    let start = vectors.count
                    for i in 0..<d { vectors.append(hnswFloatFromBytes(bytes, at: i)) }
                    norms.append(hnswVectorNorm(vectors[start...]))
                } else {
                    vectors.append(contentsOf: repeatElement(0, count: d))
                    norms.append(hnswNoVectorNorm)
                }
                nodeIndex[itemID] = Int32(nodes.count - 1)
            } else {
                // Deleted vector: placeholder tombstone preserves compact addressing.
                // A bare `continue` would shift every later node down, mis-wiring
                // neighbour edges: a neighbour list saying "node 3" would address
                // whatever landed at index 3 after the skip. NOT added to nodeIndex.
                nodes.append(Node(
                    itemID:      "",
                    modelID:     modelID,
                    vecHash:     fnv1a64([UInt8]()),  // never compared — tombstones are skipped
                    neighbours:  nodeNeighbours,
                    tombstoned:  true
                ))
                vectors.append(contentsOf: repeatElement(0, count: d))
                norms.append(hnswNoVectorNorm)
            }
        }

        // Elect entry point: the live node with the most layers (ties: lowest index).
        // Skip tombstones — nodes may include placeholder tombstones for deleted
        // vectors. Only set entryPoint if a live candidate exists.
        var bestIdx: Int32? = nil
        var bestTopLayer    = -1
        for (i, node) in nodes.enumerated() {
            guard !node.tombstoned else { continue }
            let nodeTop = node.neighbours.count - 1
            if nodeTop > bestTopLayer {
                bestTopLayer = nodeTop
                bestIdx      = Int32(i)
            }
        }
        if let b = bestIdx {
            entryPoint = b
            maxLayer   = bestTopLayer
        }
        // If bestIdx is nil (all tombstones, or empty), entryPoint stays nil —
        // cleared in the reset block above. hasGraph → false; caller falls
        // back to exact scan until the next rebuild.

        vectorStride = stride
        // RNG state reset: the loaded graph is already built, so no level-
        // assignment calls are needed until the next incremental insert.
        // The default seed (42) is used for any subsequent insertions.
        rngState = 42
        // Record the generation this graph was loaded for. The query site
        // in VectorStore checks graph.generation == serving_gen before use.
        _generation = expectedGeneration
    }
}
