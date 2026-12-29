import Foundation

extension ResidentArrayStore {
    /// Append a new (key, bytes) pair to the store.
    ///
    /// Updates both the in-memory array and the on-disk sidecar.
    /// If the tombstone ratio after the append exceeds the compaction
    /// threshold, or the models' runs have scattered (`needsCompaction()`),
    /// compact() is called automatically.
    ///
    /// - Parameters:
    ///   - key: the VectorRecordKey for this record.
    ///   - bytes: the raw vector bytes (must match array.stride).
    public func append(key: VectorRecordKey, bytes: [UInt8]) throws {
        guard bytes.count == Int(array.stride) else {
            throw SynapseKitError.invalidPayload(
                "ResidentArrayStore.append: bytes.count \(bytes.count) != stride \(array.stride)")
        }

        let newArray = Self.appendingArray(to: array, key: key, bytes: bytes)
        try persist(newArray)

        // Auto-compact if the tombstone ratio exceeds the threshold or the
        // models' runs have scattered.
        if needsCompaction() {
            try compact()
        }
    }

    /// Append N (key, bytes) pairs in one pass, writing the sidecar EXACTLY
    /// ONCE at the end.
    ///
    /// The import-scale bulk path. A batch of N records extends
    /// storage, keys, and the tombstone bitset once, extends the run table
    /// once, and performs a single sidecar write — so a bulk import of
    /// N vectors costs O(batches) sidecar writes, not O(N). The batch lands
    /// grouped by model, so it opens at most one run per model however its
    /// records interleave.
    ///
    /// Tombstoning of prior slots for replaced keys is the caller's
    /// responsibility (VectorStore tombstones replaced keys before the
    /// batch append, mirroring the table's ON CONFLICT UPDATE).
    ///
    /// - Parameter records: (key, vector bytes) pairs. Each must match stride.
    public func appendBatch(records: [(key: VectorRecordKey, bytes: [UInt8])]) throws {
        guard !records.isEmpty else { return }

        var newStorage = array.storage
        newStorage.reserveCapacity(newStorage.count + records.count * Int(array.stride))
        var newKeys = array.keys
        newKeys.reserveCapacity(newKeys.count + records.count)

        for i in modelMajorOrder(records, modelID: { $0.key.modelID }) {
            let r = records[i]
            guard r.bytes.count == Int(array.stride) else {
                throw SynapseKitError.invalidPayload(
                    "ResidentArrayStore.appendBatch: bytes.count \(r.bytes.count) != stride \(array.stride)")
            }
            newStorage.append(contentsOf: r.bytes)
            newKeys.append(r.key)
        }

        let newCount = UInt32(newKeys.count)
        var newTombstones = array.tombstones
        let wordsNeeded = (Int(newCount) + 63) / 64
        while newTombstones.count < wordsNeeded { newTombstones.append(0) }

        var newPartitions = array.modelPartitions
        ResidentVectorArray.extendPartitions(&newPartitions, keys: newKeys, from: Int(array.count))
        let newArray = ResidentVectorArray(
            kind: array.kind,
            stride: array.stride,
            count: newCount,
            storage: newStorage,
            keys: newKeys,
            modelPartitions: newPartitions,
            tombstones: newTombstones
        )

        try persist(newArray)

        if needsCompaction() {
            try compact()
        }
    }

    /// Flush a pending write-behind mutation to the sidecar.
    ///
    /// No-op when the in-memory array already matches the file (`isDirty`
    /// false). Called by `VectorStore` at quiesce points (explicit flush,
    /// store close, batch boundary). After flush the sidecar is current and
    /// `isDirty` is cleared. Auto-compaction is evaluated after the flush so
    /// deferred appends still get compacted when the tombstone ratio is high
    /// or the models' runs have scattered.
    public func flush() throws {
        guard isDirty else { return }
        try persist(array)
        if needsCompaction() {
            try compact()
        }
    }

    /// Build a new array that appends one (key, bytes) slot to `base`.
    ///
    /// Used by the eager `append` path. Does not write the sidecar.
    private static func appendingArray(
        to base: ResidentVectorArray,
        key: VectorRecordKey,
        bytes: [UInt8]
    ) -> ResidentVectorArray {
        var newStorage = base.storage
        newStorage.append(contentsOf: bytes)
        var newKeys = base.keys
        newKeys.append(key)
        let newCount = UInt32(newKeys.count)
        var newTombstones = base.tombstones
        let wordsNeeded = (Int(newCount) + 63) / 64
        while newTombstones.count < wordsNeeded { newTombstones.append(0) }
        var newPartitions = base.modelPartitions
        ResidentVectorArray.extendPartitions(&newPartitions, keys: newKeys, from: Int(base.count))
        return ResidentVectorArray(
            kind: base.kind,
            stride: base.stride,
            count: newCount,
            storage: newStorage,
            keys: newKeys,
            modelPartitions: newPartitions,
            tombstones: newTombstones
        )
    }
}
