import Foundation

extension ResidentArrayStore {
    /// The live slots of every key, built from the array on first use.
    func ensureKeyIndex() -> [VectorRecordKey: [Int]] {
        if let keyIndex { return keyIndex }
        var built: [VectorRecordKey: [Int]] = [:]
        built.reserveCapacity(Int(array.count))
        for idx in 0..<Int(array.count) where !array.isTombstoned(idx) {
            built[array.keys[idx], default: []].append(idx)
        }
        keyIndex = built
        return built
    }

    /// Tombstone the record identified by `key`.
    ///
    /// The slot is marked deleted in both memory and the sidecar. The
    /// storage bytes remain until compaction. No-op if `key` is absent.
    public func tombstone(key: VectorRecordKey) throws {
        // The key index names the key's live slots directly: no scan, and no
        // rebuild of the key index afterwards (the writes below re-assign
        // `array`, which clears it, so it is restored).
        var index = ensureKeyIndex()
        guard let slots = index.removeValue(forKey: key) else { return }
        var newTombstones = array.tombstones
        for slotIdx in slots { Self.setTombstoneBit(&newTombstones, slot: slotIdx) }

        // Tombstoning flips bits only: a tombstoned slot stays inside its
        // model's run, so storage, keys and the run table carry over.
        let newArray = ResidentVectorArray(
            kind: array.kind,
            stride: array.stride,
            count: array.count,
            storage: array.storage,
            keys: array.keys,
            modelPartitions: array.modelPartitions,
            tombstones: newTombstones
        )
        try persist(newArray)
        keyIndex = index

        if needsCompaction() {
            try compact()
        }
    }

    /// Tombstone every record matching any key in `keys` WITHOUT writing.
    ///
    /// The batch counterpart of `tombstone`. Used by `VectorStore` before a
    /// bulk `appendBatch` to retire prior slots for replaced keys in one
    /// pass — mirroring the table's ON CONFLICT UPDATE — without N sidecar
    /// rewrites. The append that follows performs the single sidecar write.
    /// No-op if none of the keys are present.
    public func tombstoneDeferred(keys: Set<VectorRecordKey>) async {
        guard !keys.isEmpty else { return }
        var index = ensureKeyIndex()
        var newTombstones = array.tombstones
        var tombstoned = false
        for key in keys {
            guard let found = index.removeValue(forKey: key) else { continue }
            for slotIdx in found {
                Self.setTombstoneBit(&newTombstones, slot: slotIdx)
                tombstoned = true
            }
        }
        guard tombstoned else { return }
        // Bits only, as in `tombstone(key:)`: storage, keys and runs carry over.
        self.array = ResidentVectorArray(
            kind: array.kind,
            stride: array.stride,
            count: array.count,
            storage: array.storage,
            keys: array.keys,
            modelPartitions: array.modelPartitions,
            tombstones: newTombstones
        )
        keyIndex = index
        isDirty = true
    }

    // MARK: - Helpers — tombstone ratio

    /// The fraction of slots that are tombstoned. Used to gate auto-compaction.
    private func tombstoneRatio() -> Double {
        let total = Int(array.count)
        guard total > 0 else { return 0 }
        // Popcount over the bitset words: O(count/64), not a per-slot probe.
        let dead = array.tombstones.reduce(0) { $0 + $1.nonzeroBitCount }
        return Double(dead) / Double(total)
    }

    /// True when the array should be compacted: the tombstone ratio is over
    /// the threshold, or the models' runs have scattered past what a scan
    /// should walk (`ResidentVectorArray.isFragmented`).
    func needsCompaction() -> Bool {
        tombstoneRatio() > compactionThreshold || array.isFragmented
    }

    // MARK: - Helpers — bitset

    /// Set tombstone bit for `slot`. UInt64 storage: clean unsigned
    /// bit ops without reinterpret casts; matches BruteForceIndex helper
    /// and the ResidentVectorArray wire format (arch spec §4.2).
    static func setTombstoneBit(_ words: inout [UInt64], slot: Int) {
        let w = slot / 64
        let b = slot % 64
        while words.count <= w { words.append(0) }
        words[w] |= (UInt64(1) << b)
    }
}
