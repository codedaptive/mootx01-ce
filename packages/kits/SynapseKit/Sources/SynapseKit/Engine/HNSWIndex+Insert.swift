import Foundation
import OSLog

extension HNSWIndex {
    // MARK: - Insert

    /// Insert a float32 vector into the HNSW graph (incremental, O(log n)).
    ///
    /// If `itemID` is already present, the existing node is tombstoned and a
    /// new node is inserted (upsert behaviour: the graph holds at most one live
    /// node per itemID).
    ///
    /// - Parameters:
    ///   - itemID: item_id from the VectorRecordKey.
    ///   - modelID: model_id from the VectorRecordKey.
    ///   - vector: float32 values. Must have the same dimensionality as all
    ///     previously inserted vectors. Mismatched dim logs a warning and no-ops.
    public func insert(itemID: String, modelID: String, vector: [Float]) {
        // Upsert: tombstone any existing node for this itemID. If that node
        // was the graph entry point, repair immediately — a tombstoned seed
        // is skipped by searchLayer and would produce zero neighbours for the
        // replacement.
        if let existingIdx = nodeIndex[itemID] {
            nodes[Int(existingIdx)].tombstoned = true
            repairEntryPoint()
        }

        let byteCount = vector.count * 4
        if let vs = vectorStride, byteCount != vs {
            hnswLog.warning("HNSWIndex.insert: dimension mismatch; expected \(vs / 4) floats, got \(vector.count). Skipped.")
            return
        }
        if vectorStride == nil { vectorStride = byteCount }

        let level = assignLevel()
        let newIdx = Int32(nodes.count)

        // Allocate the node with `level + 1` empty neighbour layers. Its vector
        // and its norm (computed here, once) go to the flat arrays at newIdx.
        let emptyLayers = [[Int32]](repeating: [], count: level + 1)
        let probeNorm = hnswVectorNorm(vector)
        nodes.append(Node(
            itemID: itemID, modelID: modelID,
            vecHash: fnv1a64(hnswLEBytes(vector)), neighbours: emptyLayers
        ))
        vectors.append(contentsOf: vector)
        norms.append(probeNorm)
        nodeIndex[itemID] = newIdx

        guard let ep = entryPoint else {
            // First node: becomes entry point at the assigned level.
            entryPoint = newIdx
            maxLayer = level
            return
        }

        var curEP = ep
        let curMaxLayer = maxLayer

        // Search from the top down to `level+1` to find the best layer-`level` entry.
        if curMaxLayer > level {
            for lc in (level + 1 ... curMaxLayer).reversed() {
                let cands = searchLayer(
                    probe: vector, probeNorm: probeNorm, entryPts: [curEP], ef: 1, layer: lc
                )
                if let nearest = cands.first { curEP = nearest.idx }
            }
        }

        // Wire connections at each layer from min(level, curMaxLayer) down to 0.
        let topWireLayer = min(level, curMaxLayer)
        if topWireLayer >= 0 {
            for lc in (0 ... topWireLayer).reversed() {
                let found = searchLayer(
                    probe: vector, probeNorm: probeNorm, entryPts: [curEP],
                    ef: hnswEfConstruction, layer: lc
                )
                // Truncation cut at mMax: (dist, vecHash, itemID) total order so
                // ties at the cap boundary do not fall to arrival order.
                let cands = withReader { r in found.sorted { r.truncationOrdered($0, $1) } }
                let selected = cands.prefix(hnswLayerCap(lc))

                // Set new node's neighbours at this layer.
                nodes[Int(newIdx)].neighbours[lc] = selected.map { $0.idx }

                // Add back-connections from each selected neighbour to the new
                // node: append under the cap, otherwise evict the weakest
                // (HNSWGraphReader.applyBackEdges, shared with the bulk build).
                for nbr in selected {
                    let proposal = [HNSWBackEdgeProposal(target: nbr.idx, layer: lc, newIdx: newIdx, seq: 0)]
                    if let list = withReader({ $0.applyBackEdges(proposal[...]) }) {
                        nodes[Int(nbr.idx)].neighbours[lc] = list
                    }
                }

                // The nearest at this layer is the entry point for the next lower layer.
                if let nearest = selected.first { curEP = nearest.idx }
            }
        }

        // Promote entry point if the new node's level is higher.
        if level > curMaxLayer {
            entryPoint = newIdx
            maxLayer = level
        }
    }
}
