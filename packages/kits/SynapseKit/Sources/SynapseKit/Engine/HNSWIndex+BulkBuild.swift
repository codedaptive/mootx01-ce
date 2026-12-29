import Foundation
import OSLog

extension HNSWIndex {
    // MARK: - Bulk build (parallel, deterministic)

    /// Build a fresh graph from `items` in the given order, in parallel.
    ///
    /// The graph is cleared first (the RNG state is kept, as `clear` keeps
    /// it). `items` are (itemID, modelID, vector) in the caller's build order;
    /// the bulk callers pass the content-stable order (B-13b). An itemID that
    /// appears more than once keeps its LAST occurrence, at that position —
    /// the row a sequence of upserting `insert`s would leave live. A vector
    /// whose dimension differs from the first admitted vector is skipped, as
    /// `insert` skips it.
    ///
    /// Scheme — rows are linked in fixed batches of `hnswBuildBatch`. For
    /// each batch:
    ///
    /// 0. ADMIT (sequential, row order): assign each row its level from the
    ///    index RNG, store its vector, norm and hash. Admitted rows have no
    ///    edges yet, so the graph reachable from the entry point is exactly
    ///    the graph as it stood at the batch start (the FROZEN graph).
    /// 1. PLAN (parallel, one task per row): descend the frozen graph from the
    ///    frozen entry point and run the efConstruction search at every layer
    ///    the row reaches, exactly as `insert` does. Add every EARLIER row of
    ///    the same batch as an exact candidate at each layer both rows reach
    ///    (those rows are invisible to the frozen graph). Cut each layer to its
    ///    cap by the (dist, vecHash, itemID) truncation order. The result is
    ///    the row's forward neighbour list per layer.
    /// 2. LINK (sequential, row order): write each row's forward lists, promote
    ///    the entry point when a row's level exceeds the current top layer, and
    ///    record a back-edge proposal (target, layer, row) for every forward
    ///    edge, in row order.
    /// 3. BACK-EDGES (parallel, one task per (target, layer)): apply that
    ///    target's proposals in row order to its list — append under the cap,
    ///    otherwise the same evict-the-weakest shrink `insert` performs. Write
    ///    the new lists back sequentially.
    ///
    /// Why it is deterministic — every input to a parallel task is fixed before
    /// the task starts and no task writes shared state: PLAN reads the frozen
    /// graph plus the batch's admitted vectors and hashes; BACK-EDGES reads the
    /// lists written by LINK and the stored vectors. Each task's output depends
    /// only on its own index and lands in that index's slot
    /// (`hnswParallelMap`), and every write to the graph happens in the
    /// sequential steps in a fixed row order. Distances are plain index-order
    /// Float sums and ties are broken by content hash and itemID. So the same
    /// rows in the same order give the same graph on every run and at every
    /// thread count, including 1. Back-edge proposals for one (target, layer)
    /// are applied in row order, the order a one-row-at-a-time link would
    /// apply them; targets are independent because a shrink reads only the
    /// target's own list.
    ///
    /// The batch graph differs from the one-row-at-a-time `insert` graph: a row
    /// finds the batch's earlier rows by exact scan instead of through their
    /// edges. Recall against brute force is the quality bar (pinned by the bulk
    /// recall test and the rebuild benchmark).
    ///
    /// - Parameters:
    ///   - items: (itemID, modelID, vector) rows in build order.
    ///   - threads: worker threads; 1 runs every stage inline. The graph does
    ///     not depend on this value.
    public func buildBulk(_ items: [(itemID: String, modelID: String, vector: [Float])], threads: Int) {
        clear()
        // Last occurrence of each itemID wins (upsert semantics).
        var last: [String: Int] = [:]
        last.reserveCapacity(items.count)
        for (i, item) in items.enumerated() { last[item.itemID] = i }
        let threads = max(1, threads)
        var batch: [(itemID: String, modelID: String, vector: [Float])] = []
        batch.reserveCapacity(hnswBuildBatch)
        var skipped = 0
        for (i, item) in items.enumerated() where last[item.itemID] == i {
            batch.append(item)
            if batch.count == hnswBuildBatch {
                skipped += linkBatch(batch, threads: threads)
                batch.removeAll(keepingCapacity: true)
            }
        }
        if !batch.isEmpty { skipped += linkBatch(batch, threads: threads) }
        if skipped > 0 {
            hnswLog.warning("HNSWIndex.buildBulk: \(skipped) rows skipped for a dimension mismatch")
        }
    }
}
