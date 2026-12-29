import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit.FloatBruteForceIndex")

extension FloatBruteForceIndex {
    /// (Re-)build the index from a resident array.
    ///
    /// For FloatBruteForceIndex the array IS the index: build() stores
    /// the reference and returns. The scan happens at search time.
    /// O(1) — the cost is the caller's cost of building the array.
    ///
    /// - Parameter array: must have kind == .float32. If a binary or
    ///   int8 array is passed, build() logs a warning and stores it
    ///   anyway; the error will surface on the first search call.
    public func build(from array: ResidentVectorArray) async {
        if array.kind != .float32 {
            log.warning("FloatBruteForceIndex.build called with kind=\(String(describing: array.kind)); expected .float32")
        }
        self.array = array
        log.debug("FloatBruteForceIndex built: \(array.count) vectors, stride \(array.stride)")
    }

    /// Add a single float32 vector record to the index.
    ///
    /// Builds a new resident array that copies the existing storage and
    /// keys and appends the record; the added record is immediately
    /// searchable on the next `search` call. Tombstoned slots are preserved.
    ///
    /// Throws `SynapseKitError.invalidPayload` if the vector kind is not float32
    /// or if the vector's byte count does not match the index's established stride
    /// (i.e. all vectors in one index must have the same dimension). A mismatched
    /// vector would corrupt the resident array and cause an out-of-bounds slice
    /// on the next `search` call — the guard makes that a thrown error instead.
    public func add(key: VectorRecordKey, vector: VectorPayload) async throws {
        guard vector.kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.add: vector.kind=\(vector.kind); expected .float32")
        }
        if array == nil {
            // First add: establishes the index's stride. All subsequent adds
            // must carry a vector.bytes.count equal to this stride.
            array = ResidentVectorArray.empty(kind: .float32, stride: UInt32(vector.bytes.count))
        }
        guard let existing = array else { return }

        // Dimension guard: a vector whose byte count differs from the established
        // stride would corrupt the resident array (storage is a flat byte buffer
        // indexed by stride*slot). Throw rather than silently corrupt.
        guard vector.bytes.count == Int(existing.stride) else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.add: vector has \(vector.bytes.count) bytes "
                + "but index stride=\(existing.stride); all vectors in one index "
                + "must share the same dimension")
        }

        // Append to the existing array: new storage, new keys list.
        var newStorage = existing.storage
        newStorage.append(contentsOf: vector.bytes)
        var newKeys = existing.keys
        newKeys.append(key)
        let newCount = existing.count + 1

        // Extend the run table for the one new slot rather than rebuilding it.
        // The key order is insert order, so a model's runs are as they were
        // added; the scan below filters each slot by key.
        var partitions = existing.modelPartitions
        ResidentVectorArray.extendPartitions(&partitions, keys: newKeys, from: Int(existing.count))

        array = ResidentVectorArray(
            kind: .float32,
            stride: existing.stride,
            count: newCount,
            storage: newStorage,
            keys: newKeys,
            modelPartitions: partitions,
            tombstones: existing.tombstones  // preserve existing tombstones; new slot is live
        )
        log.debug("FloatBruteForceIndex.add: \(newCount) vectors total")
    }

    /// Tombstone the record identified by key.
    ///
    /// The record is excluded from future searches. The underlying slot
    /// is compacted out on the next build() call.
    public func remove(key: VectorRecordKey) async throws {
        guard let arr = array else { return }

        // Find the slot index for this key.
        guard let slotIndex = arr.keys.firstIndex(of: key) else {
            // Key not present: no-op per the DenseIndex contract.
            return
        }

        // Set tombstone bit i: tombstones[i/64] |= (1 << (i%64))
        let word = slotIndex / 64
        let bit  = slotIndex % 64
        var newTombstones = arr.tombstones

        // Expand the tombstone array if the word index is out of range.
        while newTombstones.count <= word {
            newTombstones.append(0)
        }
        newTombstones[word] |= (UInt64(1) << bit)

        array = ResidentVectorArray(
            kind: arr.kind,
            stride: arr.stride,
            count: arr.count,
            storage: arr.storage,
            keys: arr.keys,
            modelPartitions: arr.modelPartitions,
            tombstones: newTombstones
        )
        log.debug("FloatBruteForceIndex.remove: tombstoned slot \(slotIndex)")
    }
}
