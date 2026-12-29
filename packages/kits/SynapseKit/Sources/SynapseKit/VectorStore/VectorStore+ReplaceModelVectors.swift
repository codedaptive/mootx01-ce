// VectorStore+ReplaceModelVectors.swift
// Replacing every vector of one model.

import Foundation
import PersistenceKit

extension VectorStore {

    /// Replace a model's ENTIRE vector set — the BATCH reindex re-embed path,
    /// deliberately SEPARATE from the shared 1-off `addPayloads` / `deleteAllVectors`
    /// (which live captures use unchanged). Those mutate the resident index PER key,
    /// and every BruteForceIndex remove/add rebuilds all partitions (O(n)), so tens
    /// of thousands of them — a full re-embed — is O(n²). This path writes the
    /// durable table in ONE transaction (bulk delete + plain insert → a single
    /// fsync, no per-row existence SELECT) and rebuilds the resident binary index
    /// ONCE from the table (O(n)).
    ///
    /// - Throws: `SynapseKitError.nonFiniteVector` when an input carries a NaN
    ///   or infinite float (SPEC B-13g); the model's rows are left untouched.
    public func replaceModelVectors(modelID: String, _ batch: [VectorPayloadInput]) async throws {
        // Finite floats only (SPEC B-13g): checked before the delete, so a
        // refused batch leaves the model's rows as they were.
        for input in batch {
            try input.payload.requireFinite("replaceModelVectors(\(input.itemID), \(input.vectorIndex))")
        }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        // Flush any in-flight deferred burst so the table is the single source of
        // truth before the resident index is rebuilt from it below.
        if deferredIndexDirty { try await publishResidentIndex() }

        // 1. Durable table writes in ONE transaction. If the model has an active
        //    'building' shadow, replace only the shadow-generation rows (serving rows
        //    remain intact to serve queries). If no shadow, replace all rows.
        let shadowGen = try await _shadowGeneration(for: modelID)
        let servingGen = try await _servingGeneration(for: modelID)
        let writeGen = shadowGen ?? servingGen

        if shadowGen != nil {
            _noteOrdinaryShadowEpoch(for: modelID, generation: writeGen)
            shadowPayloadBytes[modelID, default: 0] +=
                batch.reduce(0) { $0 + Int64($1.payload.bytes.count) }
        }

        // One transaction block: another task's write waits for it to end
        // instead of joining it, and every write goes through the block's own
        // handle, so the block is atomic on every backend (PERSISTENCEKIT_SPEC B-2a).
        try await storage.transaction { [residentRevision] txn in
            if let sg = shadowGen {
                // Shadow path: delete only shadow-generation rows for this model.
                _ = try await txn.rowStore.delete(
                    table: "vectors",
                    where: .and([
                        .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                        .eq(Column(table: "vectors", name: "generation"), .int(sg))
                    ])
                )
            } else {
                // Serving path: replace all generations for this model.
                _ = try await txn.rowStore.delete(
                    table: "vectors",
                    where: .eq(Column(table: "vectors", name: "model_id"), .text(modelID))
                )
            }
            residentRevision.bump()
            for input in batch {
                let values: [String: TypedValue] = [
                    "id":           .uuid(UUID()),
                    "item_id":      .text(input.itemID),
                    "vector_index": .int(Int64(input.vectorIndex)),
                    "model_id":     .text(input.modelID),
                    "model_version":.text(input.modelVersion),
                    "kind":         .int(Int64(input.payload.kind.rawValue)),
                    "dim":          .int(Int64(input.payload.dim)),
                    "payload":      .blob(Data(input.payload.bytes)),
                    "scale":        input.payload.scale.map { TypedValue.float(Double($0)) } ?? TypedValue.null,
                    "filed_at":     .timestamp(input.filedAt),
                    "generation":   .int(writeGen)
                ]
                _ = try await txn.rowStore.insert(table: "vectors", values: values)
                residentRevision.bump()
            }
        }

        residentRevision.bump()
        // Shadow path: table-only write. Resident structures serve the current
        // serving generation and must not be rebuilt from shadow rows.
        guard shadowGen == nil else { return }

        // 2. Rebuild the resident binary index ONCE from the durable table (O(n)),
        //    and invalidate this model's float lane so it rebuilds lazily on
        //    the next float query (SPEC B-3d): the bulk delete removed every
        //    row the float index and HNSW graph hold, so nothing resident is
        //    left to insert the replacement rows into. Kept, either would
        //    serve the deleted vectors.
        floatIndices.removeValue(forKey: modelID)
        _invalidateHNSWLane(for: modelID)
        try await _rebuildBinaryIndexFromTable()
    }
}
