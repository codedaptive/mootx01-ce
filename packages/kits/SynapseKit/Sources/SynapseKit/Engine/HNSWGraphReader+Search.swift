import Foundation

extension HNSWGraphReader {
    /// Total order used wherever a candidate list is CUT to a neighbour cap
    /// during graph construction: (dist ASC, vecHash ASC, itemID ASC).
    ///
    /// This is the universal tie-break key (SPEC B-13b): a raw index-order
    /// cut at the cap boundary would break ties by internal node index —
    /// i.e. by arrival order — making the wired topology depend on which of
    /// two equidistant nodes happened to be inserted first. The content hash
    /// makes the cut identical across independent builds of the same content;
    /// itemID remains the final backstop for byte-identical vectors, which
    /// are interchangeable for every ordering consumer.
    func truncationOrdered(
        _ a: (dist: Float, idx: Int32), _ b: (dist: Float, idx: Int32)
    ) -> Bool {
        if a.dist != b.dist { return a.dist < b.dist }
        let na = nodes[Int(a.idx)], nb = nodes[Int(b.idx)]
        if na.vecHash != nb.vecHash { return na.vecHash < nb.vecHash }
        return na.itemID < nb.itemID
    }

    /// Greedy best-first search within one HNSW layer.
    ///
    /// Implements the `SEARCH-LAYER(q, ep, ef, lc)` function from Malkov &
    /// Yashunin Algorithm 2. Returns up to `ef` nearest candidates to `probe`
    /// at layer `layer`, sorted by cosine distance ascending.
    ///
    /// For small ef (default 50–200) a sorted Array is faster than a heap
    /// because element counts are bounded and branch prediction dominates.
    func searchLayer(
        probe: UnsafeBufferPointer<Float>,
        probeNorm: Float,
        entryPts: [Int32],
        ef: Int,
        layer: Int
    ) -> [(dist: Float, idx: Int32)] {

        var visited = Set<Int32>(minimumCapacity: ef * 2)

        /// `candidates`: ordered by dist (nearest-first, popped from front).
        /// `results`: the ef-nearest found so far, dist ascending (farthest at .last).
        var candidates: [(dist: Float, idx: Int32)] = []
        var results:    [(dist: Float, idx: Int32)] = []

        // Sorted insert helper: insert `item` into a dist-ascending array.
        func insertSortedAsc(into arr: inout [(dist: Float, idx: Int32)],
                             item: (dist: Float, idx: Int32)) {
            // Binary search for insertion point.
            var lo = 0, hi = arr.count
            while lo < hi {
                let mid = (lo + hi) / 2
                if arr[mid].dist <= item.dist { lo = mid + 1 } else { hi = mid }
            }
            arr.insert(item, at: lo)
        }

        // Seed with entry points.
        for ep in entryPts {
            let epInt = Int(ep)
            guard epInt < nodes.count, !nodes[epInt].tombstoned else { continue }
            visited.insert(ep)
            let d = distance(probe, probeNorm, epInt)
            insertSortedAsc(into: &candidates, item: (d, ep))
            insertSortedAsc(into: &results,    item: (d, ep))
        }

        while !candidates.isEmpty {
            // Pop nearest candidate.
            let c = candidates.removeFirst()
            // farthest in results set.
            let fDist = results.last?.dist ?? Float.infinity

            // Early exit: even the closest unexplored candidate is farther than the
            // farthest result we already have. Greedy exploration is complete.
            if c.dist > fDist { break }

            let cInt = Int(c.idx)
            guard cInt < nodes.count else { continue }
            guard layer < nodes[cInt].neighbours.count else { continue }
            for nIdx in nodes[cInt].neighbours[layer] {
                guard !visited.contains(nIdx) else { continue }
                let nInt = Int(nIdx)
                guard nInt < nodes.count, !nodes[nInt].tombstoned else { continue }
                visited.insert(nIdx)
                let nd = distance(probe, probeNorm, nInt)
                let fDist2 = results.last?.dist ?? Float.infinity
                if nd < fDist2 || results.count < ef {
                    insertSortedAsc(into: &candidates, item: (nd, nIdx))
                    insertSortedAsc(into: &results,    item: (nd, nIdx))
                    if results.count > ef { results.removeLast() }
                }
            }
        }

        return results
    }
}
