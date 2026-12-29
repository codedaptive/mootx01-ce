// VectorStore+Tombstone.swift
// Tombstoning and forgetting resident slots.

import PersistenceKit

extension VectorStore {

    /// Tombstone every live resident slot of `itemID` whose key satisfies
    /// `matches`, in the array store and both indexes. Returns the number of
    /// slots retired; the caller applies it to `liveBinaryCount`.
    ///
    /// The keyed lookup behind every delete path: the brute-force index keeps
    /// a per-item live-slot map, so the cost is the item's own vectors rather
    /// than a snapshot and scan of the whole resident array.
    func _tombstoneResident(
        itemID: String,
        matching matches: (VectorRecordKey) -> Bool
    ) async throws -> UInt32 {
        // The hook runs while the deletion owns its publication turn.
        try await _runWriteMirrorInterleave(at: .binaryApply)
        var removed: UInt32 = 0
        for k in await bruteForceIndex.liveKeys(forItemID: itemID) where matches(k) {
            if let store = arrayStore {
                try await store.tombstone(key: k)
            }
            // Remove from both indexes so both stay coherent.
            try await bruteForceIndex.remove(key: k)
            try await mihIndex.remove(key: k)
            removed += 1
        }
        return removed
    }

    /// Remove every row at one (itemID, vectorIndex, modelID) position, in
    /// every generation, from the table and tombstone ALL matching slots in
    /// both resident indexes.
    ///
    /// The modelVersion is not available at the call site; the brute-force
    /// index's per-item slot map yields ALL live VectorRecordKeys that
    /// match (itemID, vectorIndex, modelID). Multiple slots can accumulate
    /// in the resident array when modelVersion changes across upserts: the
    /// table UNIQUE constraint (item_id, vector_index, model_id, generation)
    /// excludes modelVersion and keeps one row per position and generation, but
    /// the resident array retains a slot per modelVersion
    /// until the stale slot is explicitly tombstoned. Every slot must be
    /// tombstoned on delete so no in-memory copy of the deleted vector survives
    /// (hard-delete destruction contract).
    func _deleteAndTombstone(
        itemID: String,
        vectorIndex: UInt32,
        modelID: String
    ) async throws {
        try await _deleteRowsWithCredit(
            where: Self._rowPredicate(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID))
        residentRevision.bump()
        do {
            try await _forgetResident(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID)
        } catch {
            _markPublicationOwed(for: [])
            throw error
        }
    }

    /// The `vectors` row at one logical position, every generation.
    static func _rowPredicate(itemID: String, vectorIndex: UInt32, modelID: String) -> StoragePredicate {
        .and([
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(vectorIndex))),
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID))
        ])
    }

    /// The in-memory half of a delete, run once the row delete has committed:
    /// drop every resident copy of the vector at this logical position.
    func _forgetResident(itemID: String, vectorIndex: UInt32, modelID: String) async throws {
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        // The deleted row may have been a float32 vector for this modelID.
        // Invalidate THIS model's float index so the next findNearestFloat
        // rebuilds from the table. (See deleteAllVectors: the delete carries no
        // kind, so a lazy rebuild is the correct coherence path for the float
        // lane.) Other models' indices are untouched.
        // ramResident float coherence (SECURITY): the float lane's per-model
        // FloatBruteForceIndex IS cached in ramResident mode, so the durable
        // delete above must invalidate it or a subsequent findNearestFloat
        // returns the deleted vector from memory. Drop this model's float
        // index; it rebuilds lazily from the (now-updated) table on next use.
        // The HNSW lane is invalidated alongside: its nodes
        // own the deleted vector's raw bytes and would keep serving them.
        floatIndices.removeValue(forKey: modelID)
        _invalidateHNSWLane(for: modelID)
        // Only touch the resident BINARY array if it has been built. If not,
        // the table delete is already authoritative and the entry will be
        // absent when the array is first built on the next findNearest call.
        guard indexBuilt else { return }

        // Scan ALL slots in the brute-force array for this logical position.
        // Multiple live slots can exist when modelVersion changed across upserts
        // (stale modelVersion accumulation). Every matching slot must be
        // tombstoned so no in-memory copy survives the delete.
        // Do NOT break after the first match.
        let tombstonedCount = Int(try await _tombstoneResident(itemID: itemID) {
            $0.vectorIndex == vectorIndex && $0.modelID == modelID
        })
        if tombstonedCount > 0 {
            liveBinaryCount = liveBinaryCount > UInt32(tombstonedCount)
                ? liveBinaryCount - UInt32(tombstonedCount)
                : 0
            _selectIndex()
        }
    }
}
