// VectorStore+ReclaimVectorRows.swift
// Reclaiming retired span rows and whole-record float rows.

import PersistenceKit

extension VectorStore {

    // MARK: - Reclaim (mootx01 upgrade)

    /// Delete the rows `mootx01 upgrade` reclaims: every row of the retired
    /// model ids, and every row whose generation is not its model's serving
    /// generation. Returns the two counts.
    ///
    /// Models with a shadow build in flight (`shadow_state == "building"`)
    /// are left alone: their shadow rows are work in progress, not garbage.
    /// Matching `hnsw_graph` rows go with their vectors. The retired models'
    /// float indices and HNSW lanes are dropped; when anything was deleted,
    /// the resident BINARY index is rebuilt from the table. Float indices
    /// and HNSW lanes of models that only lost non-serving rows are left as
    /// they are. `mootx01 upgrade` calls this on the storage's one store from
    /// `shared(for:)`, so a float index or HNSW lane that any other holder of
    /// the same storage built is the one dropped and released here. Never
    /// runs inside a query path.
    @discardableResult
    public func reclaimRetiredVectorRows(
        retiredModelIDs: [String]
    ) async throws -> (retiredModelRows: Int, nonServingRows: Int) {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        var retiredRows = 0
        if !retiredModelIDs.isEmpty {
            let ids = retiredModelIDs.map { TypedValue.text($0) }
            retiredRows = try await storage.rowStore.delete(
                table: "vectors",
                where: .in(Column(table: "vectors", name: "model_id"), ids))
            residentRevision.bump()
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .in(Column(table: "hnsw_graph", name: "model_id"), ids))
            for id in retiredModelIDs {
                floatIndices.removeValue(forKey: id)
                liveFloatCounts.removeValue(forKey: id)
                _invalidateHNSWLane(for: id)
            }
        }

        // Serving generation per registered model; models with an active
        // shadow build are skipped entirely.
        var servingByModel: [String: Int64] = [:]
        var building: Set<String> = []
        let registry = try await storage.rowStore.query(
            table: "vector_generations", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        for row in registry {
            guard case let .text(model) = row["model_id"] ?? .null else { continue }
            if case let .int(gen) = row["serving_generation"] ?? .null {
                servingByModel[model] = gen
            }
            if case let .text(state) = row["shadow_state"] ?? .null, state == "building" {
                building.insert(model)
            }
        }
        // Distinct (model, generation) pairs present in the table, read
        // through a two-column projection so no payload is materialised.
        let pairRows = try await storage.rowStore.query(
            table: "vectors", where: .isTrue, orderBy: [], limit: nil, offset: nil,
            columns: ["model_id", "generation"])
        var pairs: Set<String> = []
        var stale: [(model: String, generation: Int64)] = []
        for row in pairRows {
            guard case let .text(model) = row["model_id"] ?? .null else { continue }
            let generation: Int64
            if case let .int(g) = row["generation"] ?? .null { generation = g } else { generation = 0 }
            let key = "\(model)\u{0}\(generation)"
            guard pairs.insert(key).inserted else { continue }
            if building.contains(model) { continue }
            // Unregistered models serve generation 0 (never swapped).
            if generation != (servingByModel[model] ?? 0) {
                stale.append((model, generation))
            }
        }
        var nonServingRows = 0
        for (model, generation) in stale {
            nonServingRows += try await storage.rowStore.delete(
                table: "vectors",
                where: .and([
                    .eq(Column(table: "vectors", name: "model_id"), .text(model)),
                    .eq(Column(table: "vectors", name: "generation"), .int(generation)),
                ]))
            residentRevision.bump()
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .and([
                    .eq(Column(table: "hnsw_graph", name: "model_id"), .text(model)),
                    .eq(Column(table: "hnsw_graph", name: "generation"), .int(generation)),
                ]))
        }
        if retiredRows + nonServingRows > 0 {
            try await _rebuildBinaryIndexFromTable()
        }
        return (retiredRows, nonServingRows)
    }

    /// Delete every whole-record float row (`kind` 1, the `float32`
    /// payloads the retired whole-record dense lane read) and every
    /// `hnsw_graph` row (the float lane's graph, rebuilt from those rows
    /// and useless without them), then rebuild the resident binary index
    /// and the `.vec` sidecar from the surviving rows so the sidecar's live
    /// count and generation match the serving table. Returns the two row
    /// counts. Kind 0 (binary fingerprints) and kind 2 (int8 spans) are
    /// never touched.
    ///
    /// The GLK migration capsule calls this once per populated estate.
    /// Idempotent: a vacuumed estate deletes nothing and the rebuild
    /// rewrites an identical sidecar. Never runs inside a query path.
    @discardableResult
    public func reclaimWholeRecordFloatRows() async throws -> (floatRows: Int, graphRows: Int) {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        let floatRows = try await storage.rowStore.delete(
            table: "vectors",
            where: .eq(Column(table: "vectors", name: "kind"),
                       .int(Int64(VectorKind.float32.rawValue))))
        residentRevision.bump()
        let graphRows = try await storage.rowStore.delete(table: "hnsw_graph", where: .isTrue)
        // The resident float and HNSW state described rows that are gone.
        floatIndices.removeAll()
        _invalidateAllHNSWLanes()
        try await _rebuildBinaryIndexFromTable()
        return (floatRows, graphRows)
    }
}
