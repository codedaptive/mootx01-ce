// VectorStore+BinaryWriteBehind.swift
// The resident binary write-behind mirror.

extension VectorStore {

    /// Mirror freshly upserted binary rows into the resident array and both
    /// indexes on the write-behind path (sidecar marked dirty, written at the
    /// next `flush()`).
    ///
    /// Replacement is decided by logical position (itemID, vectorIndex,
    /// modelID), NOT by full key, so a changed modelVersion is still
    /// recognised as a replacement and the stale slot is tombstoned. Matching
    /// by full key would leave stale modelVersion slots live in the resident
    /// array. Within `records`
    /// the last occurrence of a logical position wins.
    ///
    /// The live-key map is mutated in place on its stored property. Copying
    /// it into a local first would leave two references to the dictionary
    /// and copy every entry on the first mutation: one copy of everything
    /// resident per call.
    func _mirrorBinaryWriteBehind(
        _ records: [(key: VectorRecordKey, bytes: [UInt8])]
    ) async throws {
        guard !records.isEmpty else { return }
        let records = Self.dedupLastWins(records)

        // Seeds the map on first use; no suspension point lies between this
        // call returning and the in-place edits below, so the stored map is
        // still the seeded one when they run.
        _ = try await liveKeyMap()
        var staleSlotKeys = Set<VectorRecordKey>()
        var newPositionCount: UInt32 = 0
        for record in records {
            let key = record.key
            let pos = VKLogicalPos(itemID: key.itemID, vectorIndex: key.vectorIndex, modelID: key.modelID)
            if let existing = deferredLiveKeys?[pos], !existing.isEmpty {
                staleSlotKeys.formUnion(existing)
            } else {
                newPositionCount += 1
            }
            deferredLiveKeys?[pos] = [key]
        }

        if let store = arrayStore {
            // Sidecar path (write-behind): tombstone ALL prior slots for the
            // logical positions (covers stale modelVersion slots that
            // tombstoneDeferred([key]) would miss), then append the new slots
            // in one pass. The sidecar is persisted at the next quiesce point
            // via flush(); crash safety is preserved by the table-rebuild path
            // (the `vectors` table is the durable source: see VectorStore
            // header HOT-PATH note).
            //
            // The brute-force index follows the store's resident cell instead
            // of holding a snapshot of it: a second holder of the array's
            // buffers would make every append copy all of them, so indexing
            // would slow as the estate grows. Following first, so the copy the
            // index held from an earlier build is dropped before this append.
            // A search overlapping the append sees the array before or after
            // it (`ResidentArrayCell`).
            await bruteForceIndex.follow(store.residentCell)
            await store.tombstoneDeferred(keys: staleSlotKeys)
            try await store.appendBatchDeferred(records: records)
            // The MIH index is keyed by full key, so stale slots leave it by key.
            for staleKey in staleSlotKeys {
                try await mihIndex.remove(key: staleKey)
            }
        } else {
            // Memory-only path: remove all prior slots for each logical
            // position before adding the new one. BruteForceIndex.add's
            // built-in tombstoning only covers exact-key matches (same
            // modelVersion); stale slots require explicit remove() calls.
            for staleKey in staleSlotKeys {
                try await bruteForceIndex.remove(key: staleKey)
                try await mihIndex.remove(key: staleKey)
            }
            for record in records {
                try await bruteForceIndex.add(
                    key: record.key, vector: VectorPayload(kind: .binary, dim: 256, bytes: record.bytes))
            }
        }
        for record in records {
            // MIHIndex stays in sync via incremental add/update.
            try await mihIndex.add(
                key: record.key, vector: VectorPayload(kind: .binary, dim: 256, bytes: record.bytes))
        }

        // Only new logical positions change the live count (upserts keep it).
        liveBinaryCount += newPositionCount
        _selectIndex()
    }
}
