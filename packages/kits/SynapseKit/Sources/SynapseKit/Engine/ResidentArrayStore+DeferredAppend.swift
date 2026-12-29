import Foundation

extension ResidentArrayStore {
    /// Append N (key, bytes) records in one pass WITHOUT writing the sidecar.
    ///
    /// The write-behind append, used by the deferred-index window
    /// (`VectorStore.beginDeferredIndex` … `publishResidentIndex`) and by the
    /// store's batched vector writes: the
    /// records are appended in place, grouped by model as in `appendBatch`, and
    /// the sidecar is written once at `flush()`. In place means the array's
    /// buffers are moved out of the resident cell before the append so they
    /// are uniquely owned and grow amortised, instead of being copied whole
    /// for every batch; the run table is extended for the appended keys only. The cell's lock
    /// is held from the move-out to the put-back, so a search through an
    /// index that follows the cell sees the array before or after the append,
    /// never an emptied one.
    ///
    /// Tombstoning of prior slots for replaced keys is the caller's
    /// responsibility (`tombstoneDeferred`), as for `appendBatch`. Auto-
    /// compaction is not triggered here; it runs on the next eager write or
    /// after `flush()`.
    public func appendBatchDeferred(records: [(key: VectorRecordKey, bytes: [UInt8])]) throws {
        guard !records.isEmpty else { return }
        let stride = Int(residentCell.read().stride)
        for r in records where r.bytes.count != stride {
            throw SynapseKitError.invalidPayload(
                "ResidentArrayStore.appendBatchDeferred: bytes.count \(r.bytes.count) != stride \(stride)")
        }
        // The live-slot index is taken as `var` and mutated in place below:
        // a `let` here, or the property still holding it, would be a second
        // reference to the dictionary buffer and force a full copy of the
        // index on the first insert. It is restored after the append.
        var index = keyIndex
        keyIndex = nil
        let copyMappedStorage = storageMayBeMapped
        storageMayBeMapped = false
        #if DEBUG
        var copies = 0
        #endif
        residentCell.mutate { current in
            let kind = current.kind
            let strideValue = current.stride
            let start = Int(current.count)
            var storage = current.storage
            if copyMappedStorage {
                // One copy to a heap buffer the append may grow in place; the
                // mapping stays valid for any search copy still reading it.
                storage = storage.withUnsafeBytes { Data($0) }
            }
            var keys = current.keys
            var tombstones = current.tombstones
            var partitions = current.modelPartitions
            // Release the cell's references so the buffers above are unique
            // and the appends below do not copy them. No exact
            // `reserveCapacity` here: an exact reservation per single-record
            // append reallocates the buffer every time; plain `append` grows
            // it geometrically.
            current = ResidentVectorArray.empty(kind: kind, stride: strideValue)
            #if DEBUG
            // Uniqueness probe: a mutable-buffer access copies a shared buffer
            // and moves its base address, so a moved address means a second
            // reference was still held and the append below would copy.
            if Self.mutationCopies(&storage) { copies += 1 }
            if Self.mutationCopies(&keys) { copies += 1 }
            if Self.mutationCopies(&tombstones) { copies += 1 }
            if index != nil, Self.mutationCopies(&index!) { copies += 1 }
            #endif
            for i in modelMajorOrder(records, modelID: { $0.key.modelID }) {
                storage.append(contentsOf: records[i].bytes)
                keys.append(records[i].key)
            }
            let newCount = UInt32(keys.count)
            let wordsNeeded = (Int(newCount) + 63) / 64
            while tombstones.count < wordsNeeded { tombstones.append(0) }
            if index != nil {
                for idx in start..<keys.count { index![keys[idx], default: []].append(idx) }
            }
            ResidentVectorArray.extendPartitions(&partitions, keys: keys, from: start)
            current = ResidentVectorArray(
                kind: kind,
                stride: strideValue,
                count: newCount,
                storage: storage,
                keys: keys,
                modelPartitions: partitions,
                tombstones: tombstones
            )
        }
        #if DEBUG
        deferredAppendCopyCount += copies
        #endif
        keyIndex = index
        isDirty = true
    }

    #if DEBUG
    /// Test read of `deferredAppendCopyCount`.
    func deferredAppendCopyCountForTesting() -> Int { deferredAppendCopyCount }

    /// True when mutating `buffer` in place had to copy it first (the buffer
    /// was shared). Detected by the base address moving across a mutable
    /// access; empty buffers have no address and never report a copy.
    private static func mutationCopies<T>(_ buffer: inout [T]) -> Bool {
        let before = buffer.withUnsafeBufferPointer { $0.baseAddress }
        buffer.withUnsafeMutableBufferPointer { _ in }
        let after = buffer.withUnsafeBufferPointer { $0.baseAddress }
        return before != after
    }

    /// `Data` form of `mutationCopies`.
    private static func mutationCopies(_ buffer: inout Data) -> Bool {
        let before = buffer.withUnsafeBytes { $0.baseAddress }
        buffer.withUnsafeMutableBytes { _ in }
        let after = buffer.withUnsafeBytes { $0.baseAddress }
        return before != after
    }

    /// Dictionary form of `mutationCopies`. A native Dictionary is one
    /// pointer to its storage object; asking it to reserve the capacity it
    /// already has copies the storage only when it is shared, so a moved
    /// pointer means the dictionary was shared.
    private static func mutationCopies<K, V>(_ dictionary: inout [K: V]) -> Bool {
        guard MemoryLayout<[K: V]>.size == MemoryLayout<UInt>.size else { return false }
        let before = unsafeBitCast(dictionary, to: UInt.self)
        dictionary.reserveCapacity(dictionary.capacity)
        let after = unsafeBitCast(dictionary, to: UInt.self)
        return before != after
    }
    #endif
}
