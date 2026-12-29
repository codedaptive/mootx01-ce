// VectorStore+ReconcileModelVectors.swift
// Exact-key reconciliation of one model's vectors.

import Foundation
import PersistenceKit

extension VectorStore {

    /// Reconcile ONE model's partition against an explicit expected key set —
    /// the scoped rebuild the shared-content migration uses instead of
    /// `replaceModelVectors` (which clears the whole partition) against
    /// shared storage.
    ///
    /// Every row in `expected` is upserted (exact-key idempotent). Every
    /// existing row of `modelID` whose (itemID, vectorIndex) is NOT named in
    /// `expected` is deleted. Rows of other models are never read or touched.
    /// This lets a rebuild retain shared representations in place while
    /// removing only the keys no lane claims.
    ///
    /// - Returns: the count of rows deleted (stale keys) and upserted.
    /// - Throws: `SynapseKitError.invalidPayload` when an input's modelID
    ///   differs from `modelID` (a cross-partition write is a caller bug), and
    ///   `SynapseKitError.nonFiniteVector` when an input carries a NaN or
    ///   infinite float (SPEC B-13g); either way nothing is written.
    @discardableResult
    public func reconcileModelVectors(
        modelID: String,
        expected: [VectorPayloadInput]
    ) async throws -> (removed: Int, upserted: Int) {
        if let stray = expected.first(where: { $0.modelID != modelID }) {
            throw SynapseKitError.invalidPayload(
                "reconcileModelVectors(modelID: \(modelID)) received an input for "
                + "model \(stray.modelID) — cross-partition writes are not permitted")
        }
        // Finite floats only (SPEC B-13g): checked before any delete or upsert.
        for input in expected {
            try input.payload.requireFinite("reconcileModelVectors(\(input.itemID), \(input.vectorIndex))")
        }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        if deferredIndexDirty { try await publishResidentIndex() }

        // Determine the write generation: route to the active shadow if one is in flight,
        // otherwise to the serving generation. The upsert values must carry `generation`
        // or conflictColumns resolve against the column default (0).
        let shadowGenForWrite = try await _shadowGeneration(for: modelID)
        let writeGen: Int64
        if let sg = shadowGenForWrite {
            writeGen = sg
        } else {
            writeGen = try await _servingGeneration(for: modelID)
        }

        // Enumerate only the model's existing keys at writeGen (not across all
        // generations). Scoping to writeGen prevents deletions of serving-
        // generation rows during an open shadow build — without this scope,
        // staleKeys is computed across all generations and can name serving-gen
        // rows as stale relative to the shadow's expected set.
        let existingRows = try await storage.rowStore.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(writeGen))
            ]),
            orderBy: [], limit: nil, offset: nil)
        var existingKeys = Set<VectorExactKey>()
        for row in existingRows {
            guard case let .text(itemID)? = row["item_id"],
                  case let .int(vectorIndex)? = row["vector_index"] else { continue }
            existingKeys.insert(VectorExactKey(
                itemID: itemID, vectorIndex: Int(vectorIndex), modelID: modelID))
        }
        let expectedKeys = Set(expected.map {
            VectorExactKey(itemID: $0.itemID, vectorIndex: Int($0.vectorIndex), modelID: modelID)
        })
        let staleKeys = existingKeys.subtracting(expectedKeys)

        // One transaction: delete exactly the stale keys, upsert the expected
        // rows. Other models' rows are never addressed. Stale-key deletes include
        // the generation predicate to stay within writeGen's slice.
        // One transaction block: another task's write waits for it to end
        // instead of joining it, and every write goes through the block's own
        // handle, so the block is atomic on every backend (PERSISTENCEKIT_SPEC B-2a).
        try await storage.transaction { [residentRevision] txn in
            for key in staleKeys {
                _ = try await txn.rowStore.delete(
                    table: "vectors",
                    where: .and([
                        .eq(Column(table: "vectors", name: "item_id"), .text(key.itemID)),
                        .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(key.vectorIndex))),
                        .eq(Column(table: "vectors", name: "model_id"), .text(key.modelID)),
                        .eq(Column(table: "vectors", name: "generation"), .int(writeGen))
                    ])
                )
                residentRevision.bump()
            }
            for input in expected {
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
                    // Tag every row with the write generation.
                    // Without this key the upsert's conflictColumns include "generation"
                    // but values does not, so SQLite resolves against the column default
                    // (0) — rows land invisible to readers once serving_generation > 0.
                    "generation":   .int(writeGen)
                ]
                _ = try await txn.rowStore.upsert(
                    table: "vectors",
                    values: values,
                    conflictColumns: ["item_id", "vector_index", "model_id", "generation"]
                )
                residentRevision.bump()
            }
        }

        residentRevision.bump()
        // Coherence: this model's float index lazily rebuilds from the table;
        // the resident binary index is rebuilt once from the table (the
        // reconcile may have touched an arbitrary mix of keys). The HNSW lane
        // is invalidated alongside: the reconcile may have
        // removed or replaced float rows whose raw bytes the graph still owns.
        floatIndices.removeValue(forKey: modelID)
        _invalidateHNSWLane(for: modelID)
        try await _rebuildBinaryIndexFromTable()
        return (removed: staleKeys.count, upserted: expected.count)
    }
}
