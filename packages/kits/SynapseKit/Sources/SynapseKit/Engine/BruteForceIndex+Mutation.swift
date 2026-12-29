import Foundation

extension BruteForceIndex {
    // MARK: - DenseIndex — add

    /// Add one binary vector record to the index.
    ///
    /// If a record with the same `VectorRecordKey` already exists, the
    /// existing slot is tombstoned before the new one is appended (upsert
    /// semantics). The record is appended to the array's buffers in place,
    /// without copying the array. For bulk mutation, drive writes through
    /// `ResidentArrayStore`, which maintains the live array incrementally,
    /// then call `build(from:)` with the updated array.
    ///
    /// - Throws: `SynapseKitError.invalidPayload` for non-binary or
    ///   wrong-size payloads.
    public func add(key: VectorRecordKey, vector: VectorPayload) async throws {
        guard vector.kind == .binary else {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.add: vector.kind must be .binary, got \(vector.kind)")
        }
        guard vector.bytes.count == 32 else {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.add: binary vector must be 32 bytes, got \(vector.bytes.count)")
        }

        detach()
        // Tombstone any existing slot with the same key (upsert).
        let slots = liveSlots(of: key)
        // Take the array's buffers so the append below grows them in place
        // rather than copying the whole array on every add.
        let stride = array.stride
        let count = Int(array.count)
        var storage = array.storage
        var keys = array.keys
        var tombstones = array.tombstones
        var partitions = array.modelPartitions
        array = ResidentVectorArray.empty(kind: .binary, stride: stride)
        // A replaced record's old slot stays in its model's run, tombstoned.
        for slot in slots { Self.setTombstoneBit(&tombstones, slot: slot) }
        storage.append(contentsOf: vector.bytes)
        keys.append(key)
        let newCount = UInt32(keys.count)
        let wordsNeeded = (Int(newCount) + 63) / 64
        while tombstones.count < wordsNeeded { tombstones.append(0) }
        ResidentVectorArray.extendPartitions(&partitions, keys: keys, from: count)

        array = ResidentVectorArray(
            kind: .binary,
            stride: stride,
            count: newCount,
            storage: storage,
            keys: keys,
            modelPartitions: partitions,
            tombstones: tombstones
        )
        if liveSlotsByItem != nil {
            forgetSlots(slots, itemID: key.itemID)
            liveSlotsByItem?[key.itemID, default: []].append(Int(newCount) - 1)
        }
        // Records of different models added one at a time open a run each;
        // past the bound the array is regrouped so a model-scoped search keeps
        // walking few runs. Compaction renumbers the slots, so the per-item
        // slot map is dropped and rebuilt on its next use.
        if array.isFragmented {
            array = array.compacted()
            liveSlotsByItem = nil
        }
    }

    // MARK: - DenseIndex — remove

    /// Tombstone the record identified by `key`.
    ///
    /// No-op if `key` is absent. The tombstoned slot is excluded from
    /// all future searches. Storage is not reclaimed until compaction
    /// (handled by ResidentArrayStore).
    public func remove(key: VectorRecordKey) async throws {
        detach()
        let slots = liveSlots(of: key)
        guard !slots.isEmpty else { return }
        // Tombstoned in place: the slot stays inside its model's run.
        var newTombstones = array.tombstones
        for slotIdx in slots { Self.setTombstoneBit(&newTombstones, slot: slotIdx) }
        forgetSlots(slots, itemID: key.itemID)
        array = ResidentVectorArray(
            kind: .binary,
            stride: array.stride,
            count: array.count,
            storage: array.storage,
            keys: array.keys,
            modelPartitions: array.modelPartitions,
            tombstones: newTombstones
        )
    }

    /// Set bit `slot` in the tombstone bitset (UInt64 packed, bit i%64
    /// of word i/64, 0 = LSB; matches arch spec §4.2 tombstone layout
    /// and the isTombstoned accessor in ResidentVectorArray).
    static func setTombstoneBit(_ words: inout [UInt64], slot: Int) {
        let w = slot / 64
        let b = slot % 64
        while words.count <= w { words.append(0) }
        words[w] |= (UInt64(1) << b)
    }
}
