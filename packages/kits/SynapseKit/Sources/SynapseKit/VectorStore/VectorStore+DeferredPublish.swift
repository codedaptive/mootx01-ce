// VectorStore+DeferredPublish.swift
// Publishing a deferred window and flushing its pending records.

extension VectorStore {

    func _publishDeferredWindow() async throws {
        let wasDirty = deferredIndexDirty
        deferredIndexActive = false
        deferredIndexDirty = false
        let pending = deferredPendingRecords
        deferredPendingRecords = []
        let replaced = deferredReplacedKeys
        deferredReplacedKeys = []
        guard wasDirty else { return }
        // The window's one sidecar write.
        if let store = arrayStore { try await store.flush() }

        let delta = Self.dedupLastWins(pending)
        if delta.count <= Self.incrementalPublishLimit,
           incrementalPublicationCount < Self.incrementalCompactionInterval
        {
            if let store = arrayStore {
                // The array store already holds the window's appends and
                // tombstones; the brute-force index scans that array, so it
                // takes the snapshot (a reference swap) instead of re-adding
                // every record, which copies its array per add.
                await bruteForceIndex.build(from: await store.snapshot())
            } else {
                for key in replaced {
                    try await bruteForceIndex.remove(key: key)
                }
                for record in delta {
                    try await bruteForceIndex.add(
                        key: record.key, vector: VectorPayload(kind: .binary, dim: 256, bytes: record.bytes))
                }
            }
            for key in replaced {
                try await mihIndex.remove(key: key)
            }
            for record in delta {
                try await mihIndex.add(
                    key: record.key, vector: VectorPayload(kind: .binary, dim: 256, bytes: record.bytes))
            }
            incrementalPublicationCount += 1
            _selectIndex()
            return
        }

        let merged: ResidentVectorArray
        if let store = arrayStore {
            // Sidecar path: the records were staged into the array store.
            merged = await store.snapshot()
        } else {
            // Memory-only: merge every accumulated record into the pre-burst
            // snapshot in ONE pass. Dedup last-wins so a key re-ingested within
            // the window keeps its latest bytes (mergeBatchIntoSnapshot appends
            // every record, so a duplicate key must not produce two live slots).
            let cur = await bruteForceIndex.currentSnapshot()
            merged = Self.mergeBatchIntoSnapshot(
                snapshot: cur,
                records: delta
            )
        }
        await bruteForceIndex.build(from: merged)
        await mihIndex.build(from: merged)
        // Recompute the live count authoritatively from the final snapshot so any
        // incremental drift over the window is corrected.
        var liveCount: UInt32 = 0
        for i in 0..<Int(merged.count) where !merged.isTombstoned(i) { liveCount += 1 }
        liveBinaryCount = liveCount
        incrementalPublicationCount = 0
        _selectIndex()
    }

    /// Intermediate flush for the memory-only deferred buffer.
    ///
    /// Called when `deferredPendingRecords` exceeds `deferredPendingLimit` during
    /// a deferred burst. Merges the accumulated records into the resident index in
    /// one pass, clears the buffer, reseeds `deferredLiveKeys` from the resulting
    /// snapshot, and recomputes `liveBinaryCount`. `deferredIndexActive` is kept
    /// `true` so the caller's burst window continues uninterrupted — this is an
    /// internal back-pressure valve, not an end of burst.
    ///
    /// Not called for the sidecar path: with a sidecar, records are staged into
    /// `arrayStore` immediately (no in-memory buffer to flush).
    func _flushDeferredPending() async {
        guard !deferredPendingRecords.isEmpty else { return }
        let pending = Self.dedupLastWins(deferredPendingRecords)
        deferredPendingRecords = []
        deferredReplacedKeys = []
        let cur = await bruteForceIndex.currentSnapshot()
        let merged = Self.mergeBatchIntoSnapshot(snapshot: cur, records: pending)
        await bruteForceIndex.build(from: merged)
        await mihIndex.build(from: merged)
        // Recompute live count and reseed the live-key set authoritatively from
        // the flushed snapshot so subsequent replacement detection remains correct.
        var liveCount: UInt32 = 0
        var liveKeys: [VKLogicalPos: Set<VectorRecordKey>] = [:]
        for i in 0..<Int(merged.count) where !merged.isTombstoned(i) {
            liveCount += 1
            let key = merged.keys[i]
            let pos = VKLogicalPos(
                itemID: key.itemID,
                vectorIndex: key.vectorIndex,
                modelID: key.modelID
            )
            liveKeys[pos, default: []].insert(key)
        }
        liveBinaryCount = liveCount
        deferredLiveKeys = liveKeys
        incrementalPublicationCount = 0
        // deferredIndexActive stays true, deferredIndexDirty stays true.
    }
}
