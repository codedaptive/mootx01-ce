// VectorStore+ServingFloatRows.swift
//
// The one float-lane apply every serving write path shares (SPEC B-13h,
// "Graph membership follows every write"): the single-row mirror of
// `addPayload`, the batch mirror of `addPayloads` (SPEC B-3b), the install of
// rows written through a caller-supplied row store from their commit
// notifications (SPEC B-3f), and resident recovery. Each caller hands it the
// serving row each logical position holds and the generation that row was
// read or written under; the apply puts each float row into the model's
// resident exact float index and HNSW graph, and drops the model's float lane
// where a position holds no float row (change of kind).

import Foundation

extension VectorStore {

    /// The serving row at a logical position: its payload, model version and
    /// the generation it was read or written under, or nil when the position
    /// holds no row that decodes.
    typealias ServingRowUpdate = (
        position: VKLogicalPos,
        row: (payload: VectorPayload, modelVersion: String, generation: Int64)?
    )

    /// Apply `updates` to the resident float lanes, in order. The caller holds
    /// the publication turn.
    ///
    /// Every model with a float row in `updates` has its HNSW membership
    /// epoch moved before any suspension, so a rebuild, load or exact build
    /// whose table read preceded these rows abandons its install (SPEC B-13h
    /// install guard).
    ///
    /// A float32 row is added to the model's exact float index when it is
    /// built (every prior slot at the position retired first) and inserted
    /// into the model's resident HNSW graph whether or not the index is built
    /// (graph membership follows every write). Each lane takes the row only
    /// when the row's generation matches the lane's stamp; a mismatch drops
    /// the lane instead of mixing generations (SPEC B-13h lane generation).
    /// Any other row, or none, drops the model's float lane with its
    /// membership bump, so no float the key held keeps serving it (change of
    /// kind).
    func _applyServingFloatRows(_ updates: [ServingRowUpdate]) async throws {
        _bumpHNSWMembership(forFloatRowsIn: updates)
        for update in updates {
            let modelID = update.position.modelID
            guard let row = update.row, row.payload.kind == .float32 else {
                floatIndices.removeValue(forKey: modelID)
                _invalidateHNSWLane(for: modelID)
                continue
            }
            try await _applyFloatToExactIndex(update.position, row: row)
            await _applyFloatToGraph(update.position, row: row)
        }
    }

    /// Move the HNSW membership epoch of every model with a float32 row in
    /// `updates`, once per model (SPEC B-13h install guard).
    func _bumpHNSWMembership(forFloatRowsIn updates: [ServingRowUpdate]) {
        for model in Set(updates.lazy.filter { $0.row?.payload.kind == .float32 }.map(\.position.modelID)) {
            _bumpHNSWMembership(for: model)
        }
    }

    /// The row a batch leaves at each serving position: its last input's,
    /// tagged with the serving generation that input was written under, in
    /// the order the positions first appear. A non-float last input still
    /// names its position, so the apply drops that model's float lane.
    static func _lastServingRows(
        _ inputs: [(input: VectorPayloadInput, generation: Int64)]
    ) -> [ServingRowUpdate] {
        var order: [VKLogicalPos] = []
        var last: [VKLogicalPos: (input: VectorPayloadInput, generation: Int64)] = [:]
        for entry in inputs {
            let input = entry.input
            let position = VKLogicalPos(itemID: input.itemID, vectorIndex: input.vectorIndex, modelID: input.modelID)
            if last.updateValue(entry, forKey: position) == nil { order.append(position) }
        }
        return order.compactMap { position in
            last[position].map { entry in
                (position: position,
                 row: (payload: entry.input.payload, modelVersion: entry.input.modelVersion, generation: entry.generation))
            }
        }
    }

    /// The exact-index half: runs only when the model's float index is built
    /// (its presence in `floatIndices` is the built flag); otherwise the
    /// table row is picked up when `findNearestFloat` lazily builds it.
    private func _applyFloatToExactIndex(
        _ position: VKLogicalPos, row: (payload: VectorPayload, modelVersion: String, generation: Int64)
    ) async throws {
        let modelID = position.modelID
        if floatIndices[modelID] != nil, floatIndexGenerations[modelID] != row.generation {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }
        guard let modelIndex = floatIndices[modelID] else { return }
        let key = VectorRecordKey(
            itemID: position.itemID, vectorIndex: position.vectorIndex,
            modelID: modelID, modelVersion: row.modelVersion)
        // Tombstone every live slot at the position, under any model version,
        // before appending the row, mirroring the table's ON CONFLICT UPDATE
        // so a stale float vector cannot survive in the scan.
        let replaced = await modelIndex.removePosition(
            itemID: position.itemID, vectorIndex: position.vectorIndex, modelID: modelID)
        try await _runWriteMirrorInterleave(at: .floatApply)
        try await modelIndex.add(key: key, vector: row.payload)
        // The live count grows only when the row added a position; a
        // replacement leaves it unchanged, so HNSW activates when the live set
        // itself reaches hnswThreshold. A lane drop during the awaits above
        // took the index and its count away; the count then stays with the
        // lane, absent.
        if replaced == 0, floatIndices[modelID] === modelIndex {
            liveFloatCounts[modelID, default: 0] += 1
        }
    }

    /// The graph half: inserts whenever a graph is resident for the model,
    /// whether or not the float index is built (SPEC B-13h). A shadow publish
    /// installs the rebuilt graph with no float index, and the next
    /// findNearestFloat builds the index, finds this graph resident and serves
    /// it without a reload, so a row the graph missed here would never be
    /// served. A graph that already holds a live node for the item with the
    /// same float bits keeps it: no insert, no dirty mark, so applying a row
    /// again leaves no tombstone behind. Otherwise `HNSWIndex.insert`
    /// supersedes any prior node for the item. With no graph resident this is
    /// a no-op: the next qualifying query loads the persisted topology and
    /// reconciles it with the table's serving rows.
    /// Incremental inserts keep arrival order (SPEC B-13b). After an insert
    /// the partition is marked dirty for `flush()` only while the same graph
    /// is still resident: a dirty partition with no graph would make flush()
    /// delete its rows.
    private func _applyFloatToGraph(
        _ position: VKLogicalPos, row: (payload: VectorPayload, modelVersion: String, generation: Int64)
    ) async {
        let modelID = position.modelID
        if hnswIndices[modelID] != nil, hnswLaneGenerations[modelID] != row.generation {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }
        guard let graph = hnswIndices[modelID], let floats = try? row.payload.asFloats() else { return }
        if await graph.holdsLiveVector(itemID: position.itemID, vector: floats) { return }
        await graph.insert(itemID: position.itemID, modelID: modelID, vector: floats)
        if hnswIndices[modelID] === graph { hnswGraphDirty.insert(modelID) }
    }
}
