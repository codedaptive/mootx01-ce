// ResidentVectorArray.swift
//
// The packed hot-path resident array: the heart of the dense engine.
//
// Every search index (BruteForceIndex, MIHIndex, FloatBruteForceIndex) reads
// from a ResidentVectorArray. It is defined here so all indexes share the same
// in-memory format without mutual dependencies.
//
// Design:
//   - Fixed stride + contiguous = a kernel scan is a linear walk with no
//     per-row decode or allocation. Per-query row fetch and decode would
//     otherwise dominate the scan cost. Loading the array once amortises
//     the fetch cost across all queries (arch spec §3.2).
//   - The `keys` array is parallel to the vectors: keys[i] identifies the
//     record at byte offset i*stride in the storage block.
//   - Model partitioning: the array's slots are laid out so each model's
//     slots sit together, and a run table ([(modelID, range)] in slot order,
//     tiling [0, count)) names them. A model-scoped scan walks that model's
//     runs and no other slots. Keys sort itemID first, so a list in key order
//     interleaves models; every writer therefore lays records out grouped by
//     model (stable within a model), and the table is derived from the keys
//     in O(n) (`buildPartitions`) or extended for appended slots
//     (`extendPartitions`).
//
// Thread-safety: ResidentVectorArray is a struct (value type). Mutation
// (append, tombstone) is safe only from the actor that owns it. Read-only
// access (scan) is safe to share.
//
// Binary conformance: the logical layout here (kind, stride, count,
// packed bytes[], parallel keys[]) must match the on-disk .vec sidecar
// format defined in arch spec §4.2. The ResidentArrayStore is
// responsible for write/load/mmap; this type is the in-memory
// representation. The two must agree on stride and key ordering.
//
// The type is defined here only. BruteForceIndex and ResidentArrayStore
// build it from the `vectors` table and maintain it.

import Foundation

// MARK: - ResidentVectorArray

/// A packed, fixed-stride, in-memory array of vectors with a parallel
/// key index and a model run table.
///
/// Ownership and mutation are managed by the ResidentArrayStore actor.
/// This type is the data contract — the shape every index reads.
///
/// Thread-safety: value type. Safe to pass across actors once built.
public struct ResidentVectorArray: Sendable {

    // MARK: - Stored properties

    /// The numeric kind of every vector in this array.
    /// All vectors in one array have the same kind — the engine
    /// does not mix kinds in a single array.
    public let kind: VectorKind

    /// Bytes per vector slot. Binary: 32. Float32: dim×4. Int8: dim.
    /// Fixed for the lifetime of the array.
    public let stride: UInt32

    /// Total vector slot count (including tombstoned slots).
    ///
    /// Scans iterate `0..<count` and check the tombstone bitmap per slot.
    /// `liveCount` is the separate computed count of non-tombstoned slots.
    /// Compaction rebuilds the array from live slots only, resetting count.
    public let count: UInt32

    /// Raw vector bytes: count × stride bytes, contiguous, packed.
    ///
    /// Slot i occupies bytes[i*stride ..< (i+1)*stride].
    /// All slots are live unless the corresponding tombstone bit is set.
    ///
    /// Backed by `Data` so the sidecar can be memory-mapped (mmap) on
    /// load without copying 2GB+ of vector bytes into the Swift heap.
    /// When mmap-backed, only pages actually touched during a scan
    /// fault into physical RAM — the OS page cache manages residency.
    /// Heap-allocated Data works identically for in-memory construction.
    /// Both paths produce bit-identical scan results (arch spec §4.3).
    public let storage: Data

    /// Per-slot record keys, parallel to storage. keys[i] identifies
    /// the record whose vector occupies storage slot i.
    /// Invariant: keys.count == Int(count) after any compaction.
    public let keys: [VectorRecordKey]

    /// The run table: model runs tiling the slots in slot order (see
    /// `ModelPartitionEntry`). Always equal to `buildPartitions(keys:)`.
    ///
    /// A scan restricted to model_id M walks only `modelRuns(for: M)`; every
    /// slot in those ranges holds M.
    public let modelPartitions: [ModelPartitionEntry]

    /// Tombstone bitmap: bit i is set if slot i is logically deleted.
    /// Packed UInt64 words: tombstones[i/64] bit (i%64). The scan
    /// skips tombstoned slots. Compaction drops them and rebuilds
    /// this bitmap as all-zero.
    ///
    /// Using a packed UInt64 bitmap to represent deletion state is
    /// consistent with the no-Bool-stored-property doctrine
    /// (arch spec §4.2 note).
    public let tombstones: [UInt64]

    // MARK: - Initialisers

    /// Designated initialiser. Callers are responsible for consistency
    /// between kind, stride, count, storage, keys, and modelPartitions
    /// (`modelPartitions == buildPartitions(keys:)`).
    /// The ResidentArrayStore is the only production caller.
    public init(
        kind: VectorKind,
        stride: UInt32,
        count: UInt32,
        storage: Data,
        keys: [VectorRecordKey],
        modelPartitions: [ModelPartitionEntry],
        tombstones: [UInt64]
    ) {
        self.kind = kind
        self.stride = stride
        self.count = count
        self.storage = storage
        self.keys = keys
        self.modelPartitions = modelPartitions
        self.tombstones = tombstones
    }

    /// Convenience: empty array of the given kind.
    ///
    /// The binary lane uses stride 32 (fixed). Float and int8 lanes
    /// require the caller to supply the correct stride from the
    /// embedding model's output dimension.
    public static func empty(kind: VectorKind, stride: UInt32) -> ResidentVectorArray {
        ResidentVectorArray(
            kind: kind,
            stride: stride,
            count: 0,
            storage: Data(),
            keys: [],
            modelPartitions: [],
            tombstones: []
        )
    }
}
