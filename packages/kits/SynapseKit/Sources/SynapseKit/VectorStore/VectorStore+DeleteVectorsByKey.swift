// VectorStore+DeleteVectorsByKey.swift
// Exact-key batch deletion.

import PersistenceKit

extension VectorStore {

    // MARK: - Exact-key batch mutation

    /// Delete exactly the rows named by `keys` — the scoped batch-delete the
    /// shared-content migration uses instead of model-wide teardowns.
    ///
    /// Each key addresses one logical row position (itemID, vectorIndex,
    /// modelID); every modelVersion stored at that position is removed (a
    /// version bump must not orphan the stale row). Rows NOT named are never
    /// touched: one model partition may contain retained/shared keys and
    /// removed keys side by side without collateral mutation.
    ///
    /// Durable writes run in one transaction; the resident binary index is
    /// updated in one pass and float indices are invalidated only for
    /// the modelIDs the keys touch.
    public func deleteVectors(keys: [VectorExactKey]) async throws {
        guard !keys.isEmpty else { return }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // Publish any in-flight deferred burst first so the resident index
        // reflects every appended vector before we tombstone against it.
        if deferredIndexDirty { try await publishResidentIndex() }

        let keySet = Set(keys)
        try await _deleteRowsWithCredit(at: keySet)
        residentRevision.bump()
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }

        // Float coherence: a deleted key may have addressed a float row. Drop
        // ONLY the touched models' cached float indices so the next
        // findNearestFloat rebuilds them from the table; other models' float
        // indices are untouched (scoped invalidation). The HNSW lane is
        // invalidated alongside: a stale graph owns the
        // deleted vectors' raw bytes and would keep serving them.
        for modelID in Set(keySet.map(\.modelID)) {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }

        // Binary-lane coherence: tombstone every resident slot whose logical
        // position matches a deleted key, in ONE snapshot pass. Slots at other
        // positions — including other keys of the same model — are untouched.
        if indexBuilt {
            var removed: UInt32 = 0
            do {
                for itemID in Set(keySet.map(\.itemID)) {
                    removed += try await _tombstoneResident(itemID: itemID) { k in
                        keySet.contains(VectorExactKey(
                            itemID: k.itemID, vectorIndex: Int(k.vectorIndex), modelID: k.modelID))
                    }
                }
            } catch {
                _markPublicationOwed(for: [])
                throw error
            }
            if removed > 0 {
                liveBinaryCount = liveBinaryCount > removed ? liveBinaryCount - removed : 0
                _selectIndex()
            }
        }
    }
}
