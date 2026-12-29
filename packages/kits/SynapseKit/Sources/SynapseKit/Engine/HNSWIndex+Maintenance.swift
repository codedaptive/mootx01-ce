import Foundation
import OSLog

extension HNSWIndex {
    // MARK: - Maintenance duties

    /// Tombstone a node by item_id (pre-step for BETA compaction).
    ///
    /// Tombstoned nodes are excluded from search results and skipped during
    /// graph traversal. Dead edges pointing to a tombstone are not immediately
    /// removed; they are cleaned up during the next compact() call. This is
    /// the "wear" model: tombstones accumulate until BETA.
    public func tombstone(itemID: String) {
        guard let idx = nodeIndex[itemID] else { return }
        nodes[Int(idx)].tombstoned = true
        // Entry-point invariant: tombstoning the entry node
        // must re-seed the entry point, or search goes dark for the whole
        // partition while live nodes remain.
        repairEntryPoint()
    }

    /// Re-seed `entryPoint` if it refers to a tombstoned node.
    ///
    /// Invariant: whenever `liveCount > 0`,
    /// `entryPoint` refers to a live, non-tombstoned node. Called after any
    /// tombstoning mutation (insert upsert path, tombstone). Picks the live
    /// node with the most neighbour layers (highest top layer = `maxLayer`);
    /// ties resolve to the lowest array index for determinism. O(n) scan,
    /// but only runs when the entry node was actually tombstoned.
    func repairEntryPoint() {
        // Bounds guard: a stale entryPoint from a prior load can be past the end
        // of the rebuilt nodes array.
        if let ep = entryPoint, Int(ep) < nodes.count, !nodes[Int(ep)].tombstoned {
            return // entry point is live — nothing to repair
        }
        var bestIdx: Int32? = nil
        var bestLayer = -1
        for (i, node) in nodes.enumerated() {
            guard !node.tombstoned else { continue }
            let topLayer = node.neighbours.count - 1
            if topLayer > bestLayer {
                bestLayer = topLayer
                bestIdx = Int32(i)
            }
        }
        if let b = bestIdx {
            entryPoint = b
            maxLayer = bestLayer
        } else {
            entryPoint = nil
            maxLayer = 0
        }
    }

    /// Rebuild the graph from live nodes, dropping all tombstones (BETA duty).
    ///
    /// O(n log n) where n is the live count. Dead nodes and their inbound edges
    /// are permanently removed. The graph is rebuilt by `buildBulk` in the
    /// CONTENT-STABLE bulk build order (SPEC B-13b): live rows sorted by
    /// (vecHash ASC, itemID ASC), so a bulk rebuild from the same row set
    /// produces the identical graph regardless of the original arrival order
    /// and of the thread count.
    public func compact() {
        // Snapshot live nodes. A node with no usable vector (hnswNoVectorNorm)
        // cannot be re-inserted at the graph's dimension and is dropped, as an
        // insert of it would be.
        let d = dim
        var snapshot: [(itemID: String, modelID: String, vector: [Float], vecHash: UInt64)] = []
        for (i, node) in nodes.enumerated() where !node.tombstoned && norms[i] != hnswNoVectorNorm {
            snapshot.append((node.itemID, node.modelID, Array(vectors[(i * d)..<((i + 1) * d)]), node.vecHash))
        }
        guard !snapshot.isEmpty else { clear(); return }
        // Content-stable bulk build order: (fnv1a64(payload bytes) ASC, itemID
        // ASC). Identical content yields an identical insertion sequence — and
        // therefore an identical graph — across independent rebuilds; itemID is
        // the backstop only for byte-identical (interchangeable) vectors.
        snapshot.sort { a, b in
            a.vecHash != b.vecHash ? a.vecHash < b.vecHash : a.itemID < b.itemID
        }
        // Parallel deterministic bulk build (see buildBulk); it clears first.
        buildBulk(snapshot.map { ($0.itemID, $0.modelID, $0.vector) }, threads: hnswDefaultBuildThreads())
        hnswLog.info("HNSWIndex.compact: rebuilt with \(self.nodes.count) live nodes")
    }

    /// Clear the entire graph (the first step of `buildBulk`; no cadence calls it).
    ///
    /// Drops all nodes, connections, vectors and norms. O(n): releasing the node
    /// array releases each node's neighbour lists and strings.
    /// After clear(), the next insert or rebuild starts a fresh graph from an empty state.
    public func clear() {
        nodes.removeAll(keepingCapacity: false)
        nodeIndex.removeAll(keepingCapacity: false)
        entryPoint = nil
        maxLayer = 0
        vectorStride = nil
        vectors.removeAll(keepingCapacity: false)
        norms.removeAll(keepingCapacity: false)
        hnswLog.info("HNSWIndex.clear: graph cleared")
    }
}
