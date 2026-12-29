// VectorStore+HNSWRebuildAttempt.swift
// One guarded HNSW rebuild attempt.

import OSLog
import PersistenceKit

extension VectorStore {

    /// One HNSW rebuild attempt for `modelID`: the whole of
    /// `rebuildHNSWIndex(for:)`, reporting whether it applied its table read
    /// or abandoned it. Each attempt takes its own flip epoch and membership
    /// stamp before its table read, so a retry reads the rows the write that
    /// abandoned the previous attempt committed. The fetched generation stamps
    /// the graph; a newer cached selection abandons the install.
    func _rebuildHNSWIndexAttempt(for modelID: String) async throws -> HNSWRebuildOutcome {
        try await _observeCommittedChangesWithAddresses()
        let epoch = registryFlipEpoch
        // Taken before the table read: any serving row change after it makes
        // the read stale for this model.
        let stamp = _hnswMembershipStamp(for: modelID)
        let servingGen = try await _servingGeneration(for: modelID)
        var records = try await _fetchFloatRecords(modelID: modelID, generation: servingGen)
        guard !records.isEmpty else {
            // An empty read that overlapped a publish flip may describe a
            // generation that rolls back; it decides no delete.
            guard _registryReadIsCommitted(since: epoch) else { return .abandoned }
            // A write that landed after the empty read decides no delete either.
            guard _hnswMembershipUnchanged(since: stamp, for: modelID) else { return .abandoned }
            hnswIndices.removeValue(forKey: modelID)
            // Remove any stale persisted rows for an empty partition.
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID))
            )
            return .applied
        }
        let hnsw = HNSWIndex()
        // Content-stable bulk build order (SPEC B-13b): sort rows by
        // (fnv1a64(payload bytes) ASC, key ASC) before insertion so identical
        // content yields an identical graph across independent builds.
        // _fetchFloatRecords sorts by key alone, and keys ride per-run-random
        // item UUIDs — that order is stable within one estate but NOT across
        // provisionings of the same content. The key remains
        // the final backstop for byte-identical vectors, which are
        // interchangeable for every ordering consumer.
        var buildOrder = records.map { (hash: fnv1a64($0.payload.bytes), rec: $0) }
        buildOrder.sort { a, b in
            a.hash != b.hash ? a.hash < b.hash : a.rec.key < b.rec.key
        }
        let recordCount = records.count
        var items: [(itemID: String, modelID: String, vector: [Float])] = []
        items.reserveCapacity(buildOrder.count)
        for entry in buildOrder {
            if let floats = try? entry.rec.payload.asFloats() {
                items.append((itemID: entry.rec.key.itemID, modelID: modelID, vector: floats))
            }
        }
        // The payload bytes are no longer needed; free them before the graph
        // allocates its own vector store.
        buildOrder = []
        records = []
        // BUILD SPEED:
        //
        // 1. Stored norms. Each node's vector norm is computed ONCE when the
        //    node is created and kept beside the vector; every cosine distance
        //    divides by stored norms instead of re-summing the node's squares
        //    on each call. The norm is the same index-order Float sum that
        //    re-summing on each call would give, so every distance — and
        //    therefore the graph and every search result — is bit-identical to
        //    computing the norm per call.
        //
        // 2. Parallel deterministic build. `buildBulk` links rows in fixed
        //    batches of hnswBuildBatch: each batch's neighbour searches run on
        //    worker threads against the graph as it stood at the batch start
        //    (plus an exact scan of the batch's earlier rows), then edges are
        //    written sequentially in row order, and back-edge shrinks run in
        //    parallel per target in row order. No task writes shared state and
        //    every write happens in a fixed order, so the same rows in the same
        //    order give the same graph on every run, at every thread count. Full argument on HNSWIndex.buildBulk.
        await hnsw.buildBulk(items, threads: hnswDefaultBuildThreads())
        // Persist the graph under the generation its rows were fetched from,
        // so a load never pairs another generation's vectors with this topology.
        await hnsw.setGeneration(servingGen)
        try await _runHNSWInstallInterleave(at: .rebuild)
        // A publish flip that overlapped the reads above may have shown them a
        // generation that rolls back. The graph built from them is neither
        // installed nor persisted; the resident graph and the persisted rows
        // stay as they were. A committed publish rebuilds every model it swaps
        // once its flip closes.
        guard _registryReadIsCommitted(since: epoch) else { return .abandoned }
        // A serving write, delete or invalidation of this model since the
        // stamp is missing from this graph or still in it. The graph is
        // abandoned unpersisted; the resident graph, which that change
        // already reached, stays, or the next query loads. A swap retries the
        // attempt (SPEC B-13h).
        guard _hnswMembershipUnchanged(since: stamp, for: modelID) else { return .abandoned }
        guard (servingGenerations[modelID] ?? servingGen) == servingGen else { return .abandoned }
        hnswIndices[modelID] = hnsw
        hnswLaneGenerations[modelID] = servingGen
        liveFloatCounts[modelID] = UInt32(recordCount)
        // Persist the freshly built graph to hnsw_graph so subsequent process
        // launches load the topology from disk rather than rebuilding. Track
        // rebuild count (distinguishes disk-load from rebuild in tests).
        try await _persistHNSWGraph(for: modelID)
        hnswBuildCount[modelID, default: 0] += 1
        log.info("VectorStore: HNSW graph rebuilt for modelID=\(modelID, privacy: .public), nodes=\(recordCount), generation=\(servingGen)")
        return .applied
    }
}
