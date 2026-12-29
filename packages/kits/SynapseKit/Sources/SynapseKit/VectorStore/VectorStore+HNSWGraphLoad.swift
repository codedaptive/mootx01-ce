// VectorStore+HNSWGraphLoad.swift
// Loading a persisted HNSW topology on the query path.
// Over 150 lines: one function (_loadHNSWGraphIfPresent, 151 lines with its doc comment);
// splitting it would change logic.

import Foundation
import OSLog
import PersistenceKit

extension VectorStore {

    /// Load the HNSW graph for one modelID partition from the `hnsw_graph`
    /// table, if rows exist.
    ///
    /// Queries `hnsw_graph` for all rows matching `modelID`. If none exist,
    /// returns without mutating `hnswIndices` (caller falls back to exact scan).
    /// If rows exist, fetches the serving-generation float vectors from `vectors`,
    /// reconstructs the `HNSWIndex` from the persisted topology + float bytes,
    /// and inserts missing rows one at a time in (fnv1a64(bytes), key) order
    /// (SPEC B-13h). Installs the graph in `hnswIndices[modelID]` and marks it
    /// dirty if any rows were inserted, so `flush()` persists the grown topology.
    ///
    /// This is the only graph-load path on the query side. The query path NEVER
    /// triggers an inline rebuild — if no rows exist, the fallback is exact scan
    /// until a swap of the model builds a first graph.
    ///
    /// Install guard (SPEC B-13h): the load installs only into a vacant slot,
    /// so it never replaces a graph a rebuild or another load installed while
    /// it was reading. A serving write, delete or invalidation of `modelID`
    /// between its table reads and the install abandons the loaded graph; the
    /// caller answers from the exact index and the next query loads again.
    /// The topology and vectors share one fetched generation; a newer cached
    /// serving selection also abandons the install.
    func _loadHNSWGraphIfPresent(for modelID: String) async throws {
        try await _observeCommittedChangesWithAddresses()
        // The epoch taken first tells whether a publish flip overlapped the
        // serving-generation read below.
        let epoch = registryFlipEpoch
        // Taken before the table reads: any serving row change after it makes
        // the loaded graph stale for this model.
        let stamp = _hnswMembershipStamp(for: modelID)
        // Query all hnsw_graph rows for this modelID.
        let dbRows = try await storage.rowStore.query(
            table: "hnsw_graph",
            where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        guard !dbRows.isEmpty else { return }

        // Fetch the current serving generation so we only load matching rows.
        // Rows of any other generation (a stale graph from a prior generation)
        // are dropped by the engine; with no matching row the graph is absent and
        // the query path falls back to exact scan.
        let servingGen = try await _servingGeneration(for: modelID)

        // Decode rows to HNSWIndex.GraphRow values and build itemID → nodeIdx.
        // Persisted graph rows are UNTRUSTED input: every
        // INTEGER is converted with a checked cast and bounds-tested BEFORE it
        // can size an allocation downstream. `Int32(exactly:)` rejects negative
        // and out-of-i32-range Int64 values without trapping (a plain `Int32(v)`
        // traps on overflow — house-style rule: no unguarded narrowing).
        //
        // One invalid row abandons the WHOLE graph load: this mirrors
        // the engine's own policy — `loadFromGraphRows` rejects on the first bad
        // row — so both layers agree: partial topology from corrupt state is worse
        // than a clean exact-scan fallback until a swap of the model builds a fresh graph.
        var graphRows: [HNSWIndex.GraphRow] = []
        var itemIDToNodeIdx: [String: Int32] = [:]
        for dbRow in dbRows {
            guard case let .int(rawNodeIdx) = dbRow["node_idx"] ?? .null,
                  case let .text(nodeID)    = dbRow["node_id"]  ?? .null,
                  case let .int(rawLayer)   = dbRow["layer"]    ?? .null,
                  case let .blob(nb)        = dbRow["neighbours"] ?? .null
            else { return }
            // Checked narrowing: node_idx must be ≥ 0 and fit Int32.
            guard let nodeIdx = Int32(exactly: rawNodeIdx), nodeIdx >= 0 else { return }
            // layer must be ≥ 0 and within the level-generation cap.
            guard rawLayer >= 0, rawLayer <= Int64(hnswMaxPersistedLayer) else { return }
            let layer = Int(rawLayer)
            // neighbours: packed LE i32 — must be whole i32s within the fan-out cap.
            guard nb.count % 4 == 0, nb.count <= hnswM0 * 4 else { return }
            // Decode generation (v6+). Default 0 for v5 estates.
            let rowGen: Int64
            switch dbRow["generation"] ?? .null {
            case let .int(g): rowGen = g
            default:          rowGen = 0
            }
            graphRows.append(HNSWIndex.GraphRow(
                nodeIdx:        nodeIdx,
                nodeID:         nodeID,
                layer:          layer,
                neighboursBlob: nb,
                generation:     rowGen
            ))
            // Only the first row for each node establishes the idx mapping;
            // subsequent layers for the same node reuse the same nodeIdx.
            if itemIDToNodeIdx[nodeID] == nil {
                itemIDToNodeIdx[nodeID] = nodeIdx
            }
        }
        guard !graphRows.isEmpty else { return }

        // Fetch serving-generation float records and build nodeBytes keyed by nodeIdx.
        // Nodes whose float vector was deleted between persist and load get a
        // placeholder tombstone from loadFromGraphRows, which keeps node addressing
        // compact. Tombstones are excluded from search and dropped at the next
        // BETA compaction or swap. Collect rows absent from the persisted topology
        // for incremental insertion after that topology has loaded (SPEC B-13h).
        let floatRecords = try await _fetchFloatRecords(modelID: modelID, generation: servingGen)
        var nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [:]
        var missingRecords: [(key: VectorRecordKey, payload: VectorPayload)] = []
        nodeBytes.reserveCapacity(floatRecords.count)
        for rec in floatRecords {
            if let nodeIdx = itemIDToNodeIdx[rec.key.itemID] {
                nodeBytes[nodeIdx] = (itemID: rec.key.itemID, bytes: rec.payload.bytes)
            } else {
                missingRecords.append(rec)
            }
        }

        // Reconstruct the HNSW graph from persisted topology + float bytes.
        // Pass expectedGeneration so loadFromGraphRows rejects rows that belong
        // to a retired generation.
        // modelID is passed so loaded nodes carry the correct partition tag;
        // HNSWIndex.search filters by node.modelID == modelID and returns empty
        // for nodes with the default empty string modelID.
        let hnsw = HNSWIndex()
        await hnsw.loadFromGraphRows(graphRows, nodeBytes: nodeBytes, modelID: modelID,
                                     expectedGeneration: servingGen)
        guard await hnsw.hasGraph else { return }
        // Use the rebuild's content-stable B-13b order without a bulk build.
        var insertOrder = missingRecords.map { (hash: fnv1a64($0.payload.bytes), rec: $0) }
        insertOrder.sort { a, b in
            a.hash != b.hash ? a.hash < b.hash : a.rec.key < b.rec.key
        }
        var insertedCount = 0
        for entry in insertOrder {
            if let floats = try? entry.rec.payload.asFloats() {
                await hnsw.insert(itemID: entry.rec.key.itemID, modelID: modelID, vector: floats)
                insertedCount += 1
            }
        }
        try await _runHNSWInstallInterleave(at: .load)
        // A load that overlapped a publish flip may have matched the rows of a
        // generation that rolls back. It is not stored; the caller answers
        // from the exact index.
        guard _registryReadIsCommitted(since: epoch) else { return }
        // A serving write, delete or invalidation of this model since the
        // stamp is missing from this graph or still in it: abandon it, the
        // next query loads again (SPEC B-13h).
        guard _hnswMembershipUnchanged(since: stamp, for: modelID) else { return }
        // A graph installed while this load was reading is never replaced.
        guard hnswIndices[modelID] == nil else { return }
        guard (servingGenerations[modelID] ?? servingGen) == servingGen else { return }
        hnswIndices[modelID] = hnsw
        hnswLaneGenerations[modelID] = servingGen
        if insertedCount > 0 {
            hnswGraphDirty.insert(modelID)
        }
        log.info("VectorStore: HNSW graph loaded from table for modelID=\(modelID, privacy: .public), rows=\(graphRows.count), inserted=\(insertedCount)")
    }
}
