import Foundation

extension HNSWIndex {
    /// Link one batch of rows into the graph (stages 0–3 of `buildBulk`).
    /// Returns the number of rows skipped for a dimension mismatch.
    func linkBatch(
        _ batch: [(itemID: String, modelID: String, vector: [Float])], threads: Int
    ) -> Int {
        // The frozen graph every PLAN task searches.
        let frozenEP = entryPoint
        let frozenMax = maxLayer

        // Stage 0 — ADMIT (sequential, row order).
        var members: [(idx: Int32, level: Int)] = []
        members.reserveCapacity(batch.count)
        var skipped = 0
        for item in batch {
            let byteCount = item.vector.count * 4
            if let vs = vectorStride {
                guard vs == byteCount else { skipped += 1; continue }
            } else {
                vectorStride = byteCount
            }
            let level = assignLevel()
            let idx = Int32(nodes.count)
            nodes.append(Node(
                itemID: item.itemID, modelID: item.modelID,
                vecHash: fnv1a64(hnswLEBytes(item.vector)),
                neighbours: [[Int32]](repeating: [], count: level + 1)
            ))
            norms.append(hnswVectorNorm(item.vector))
            vectors.append(contentsOf: item.vector)
            nodeIndex[item.itemID] = idx
            members.append((idx, level))
        }

        // Stage 1 — PLAN (parallel): each row's forward lists per layer.
        let rows = members
        let plans: [[[Int32]]] = withReader { r in
            hnswParallelMap(rows.count, threads: threads) { p in
                r.planBatchRow(members: rows, p: p, frozenEP: frozenEP, frozenMax: frozenMax)
            }
        }

        // Stage 2 — LINK (sequential, row order).
        var proposals: [HNSWBackEdgeProposal] = []
        for (p, plan) in plans.enumerated() {
            let (idx, level) = members[p]
            for (lc, list) in plan.enumerated() {
                for target in list {
                    proposals.append(HNSWBackEdgeProposal(
                        target: target, layer: lc, newIdx: idx, seq: proposals.count))
                }
                nodes[Int(idx)].neighbours[lc] = list
            }
            if entryPoint == nil || level > maxLayer {
                entryPoint = idx
                maxLayer = level
            }
        }

        // Stage 3 — BACK-EDGES (parallel per (target, layer), each target's
        // proposals in row order: `seq` is the final sort key).
        proposals.sort { ($0.target, $0.layer, $0.seq) < ($1.target, $1.layer, $1.seq) }
        var groups: [Range<Int>] = []
        var start = 0
        for i in proposals.indices.dropFirst()
        where (proposals[i].target, proposals[i].layer) != (proposals[start].target, proposals[start].layer) {
            groups.append(start..<i)
            start = i
        }
        if !proposals.isEmpty { groups.append(start..<proposals.count) }
        let sortedProposals = proposals
        let ranges = groups
        let updates: [[Int32]?] = withReader { r in
            hnswParallelMap(ranges.count, threads: threads) { g in
                r.applyBackEdges(sortedProposals[ranges[g]])
            }
        }
        for (range, update) in zip(groups, updates) {
            if let list = update {
                let first = proposals[range.lowerBound]
                nodes[Int(first.target)].neighbours[first.layer] = list
            }
        }
        return skipped
    }
}
