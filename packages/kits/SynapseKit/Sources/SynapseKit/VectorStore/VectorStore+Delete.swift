// VectorStore+Delete.swift
// Deleting an item's vectors and destroying the store's rows.

import OSLog
import PersistenceKit

extension VectorStore {

    // MARK: - Delete

    /// Delete the row at (itemID, vectorIndex=0, modelID). No-op if not present.
    ///
    /// Removes from the `vectors` table AND tombstones the corresponding
    /// slot in the resident array so future findNearest calls skip it.
    public func deleteVector(itemID: String, modelID: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // If a deferred-index burst is in flight, publish it first so the resident
        // index reflects every appended vector before we tombstone against it.
        if deferredIndexDirty { try await publishResidentIndex() }
        try await _deleteAndTombstone(itemID: itemID, vectorIndex: 0, modelID: modelID)
    }

    /// Delete all rows for (itemID, modelID) regardless of vector_index.
    /// Used for multi-vector items where all token vectors must be removed.
    public func deleteAllVectors(itemID: String, modelID: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // Publish any in-flight deferred burst first (see deleteVector).
        if deferredIndexDirty { try await publishResidentIndex() }
        try await _deleteRowsWithCredit(where: .and([
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID))
        ]))
        residentRevision.bump()
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        // The deletion may have removed float32 rows for this modelID.
        // Invalidate THIS model's float index so the next findNearestFloat
        // rebuilds it from the table (the authoritative source) rather than
        // scanning stale float slots. The delete call carries no kind, so we
        // cannot tombstone selectively here; a lazy rebuild is correct and is
        // paid once on next search. Other models' indices are untouched
        // (dropping the map entry is the invalidation).
        // ramResident float coherence (SECURITY): drop this model's cached
        // FloatBruteForceIndex so a subsequent findNearestFloat cannot return
        // the just-deleted vectors from memory. The HNSW lane is invalidated
        // alongside: its nodes own raw vector bytes, so a
        // stale graph would keep serving the deleted content.
        floatIndices.removeValue(forKey: modelID)
        _invalidateHNSWLane(for: modelID)
        // Tombstone every resident slot for this (itemID, modelID) pair.
        // Only if the index has been built — if not, the delete is already
        // reflected in the table and will be absent on first build.
        if indexBuilt {
            // Resolve the item's live keys through the brute-force index's
            // per-item slot map (the backing store for both indexes).
            let removed: UInt32
            do {
                removed = try await _tombstoneResident(itemID: itemID) { $0.modelID == modelID }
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

    /// Outside an open publish flip, rebuild the sidecar and binary pair from
    /// a validated committed snapshot, restore generation routing and drop
    /// changed, owed or generation-stale float/HNSW lanes for lazy rebuild.
    /// During a flip, serve a transient binary pair and leave publication owed
    /// for committed recovery.
    /// Never accept a sidecar by live count: a re-embed can change every vector
    /// at the same count. Used by re-embed, publish, reclaim and reconcile.
    func _rebuildBinaryIndexFromTable() async throws {
        if registryFlipsOpen > 0 {
            _markPublicationOwed(for: [])
            while registryFlipsOpen > 0 {
                if try await _serveBinaryReadDuringFlip() { return }
                if !publicationOwed { return }
            }
        }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        _markPublicationOwed(for: [])
        do {
            try await _recoverResidentState()
        } catch {
            throw _retainPublicationFailure(error)
        }
    }

    // MARK: - Lifecycle

    /// Destroy all vector rows in this store.
    ///
    /// Deletes every row from the `vectors` table AND resets the resident
    /// array to empty. Called by
    /// `GeniusLocusKit.destroy(storage:corpusStorage:handle:)` as part of
    /// the coordinated estate teardown path. After this call the backing
    /// storage still exists (schema intact) but contains no vector data.
    ///
    /// Backing storage must remain available for the row deletions and any
    /// sidecar rebuild. GLK calls this method before closing the estate.
    public func destroyAllVectors() async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        _ = try await storage.rowStore.delete(
            table: "vectors",
            where: .like(Column(table: "vectors", name: "id"), "%")
        )
        residentRevision.bump()
        _ = try await storage.rowStore.delete(table: "hnsw_graph", where: .isTrue)
        floatIndices.removeAll()
        _invalidateAllHNSWLanes()
        try await _rebuildBinaryIndexFromTable()
        deferredIndexActive = false
        log.info("VectorStore.destroyAllVectors: all rows deleted, resident array and HNSW lane reset")
    }
}
