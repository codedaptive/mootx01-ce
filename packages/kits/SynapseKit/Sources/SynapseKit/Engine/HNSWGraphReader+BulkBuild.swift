import Foundation

extension HNSWGraphReader {
    /// Bulk-build stage 1 for batch row `p`: forward neighbour lists for
    /// layers 0...level, from the frozen graph plus the batch's earlier rows.
    func planBatchRow(
        members: [(idx: Int32, level: Int)], p: Int, frozenEP: Int32?, frozenMax: Int
    ) -> [[Int32]] {
        let (idx, level) = members[p]
        let probe = vector(Int(idx))
        let probeNorm = norms[Int(idx)]
        var cands = [[(dist: Float, idx: Int32)]](repeating: [], count: level + 1)

        if let ep = frozenEP {
            // Same descent and per-layer search as `insert`, over the frozen graph.
            var curEP = ep
            if frozenMax > level {
                for lc in (level + 1 ... frozenMax).reversed() {
                    let c = searchLayer(probe: probe, probeNorm: probeNorm, entryPts: [curEP], ef: 1, layer: lc)
                    if let nearest = c.first { curEP = nearest.idx }
                }
            }
            for lc in (0 ... min(level, frozenMax)).reversed() {
                let found = searchLayer(
                    probe: probe, probeNorm: probeNorm, entryPts: [curEP],
                    ef: hnswEfConstruction, layer: lc
                )
                let c = found.sorted { truncationOrdered($0, $1) }
                if let nearest = c.first { curEP = nearest.idx }
                cands[lc] = c
            }
        }

        // Earlier rows of this batch: exact candidates at every shared layer.
        for q in 0..<p {
            let (qIdx, qLevel) = members[q]
            let d = distance(probe, probeNorm, Int(qIdx))
            for lc in 0 ... min(level, qLevel) { cands[lc].append((d, qIdx)) }
        }

        return cands.enumerated().map { lc, c in
            c.sorted { truncationOrdered($0, $1) }.prefix(hnswLayerCap(lc)).map { $0.idx }
        }
    }

    /// Back-edge rule shared by `insert` and bulk-build stage 3: the target's
    /// new list after applying `group`'s proposals (one target, one layer) in
    /// order — append under the cap, otherwise compute the target's distance
    /// to each live current neighbour plus the new node and keep the cap
    /// nearest by the truncation order. Nil when the target takes no edge
    /// (tombstoned, out of range, or below that layer).
    func applyBackEdges(_ group: ArraySlice<HNSWBackEdgeProposal>) -> [Int32]? {
        guard let first = group.first else { return nil }
        let t = Int(first.target), lc = first.layer
        guard t < nodes.count, !nodes[t].tombstoned, lc < nodes[t].neighbours.count else { return nil }
        let cap = hnswLayerCap(lc)
        let tVec = vector(t)
        let tNorm = norms[t]
        var list = nodes[t].neighbours[lc]
        for proposal in group {
            if list.count < cap {
                list.append(proposal.newIdx)
            } else {
                var conns: [(dist: Float, idx: Int32)] = list.compactMap { cidx in
                    let ci = Int(cidx)
                    guard ci < nodes.count, !nodes[ci].tombstoned else { return nil }
                    return (distance(tVec, tNorm, ci), cidx)
                }
                conns.append((distance(tVec, tNorm, Int(proposal.newIdx)), proposal.newIdx))
                conns.sort { truncationOrdered($0, $1) }
                list = conns.prefix(cap).map { $0.idx }
            }
        }
        return list
    }
}
