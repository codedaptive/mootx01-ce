// Over 150 lines: the design header and the actor's stored properties with their docs
// and its init, which stay in the main declaration; the methods live in the
// ResidentArrayStore+*.swift files.

// ResidentArrayStore.swift
//
// Packed on-disk .vec sidecar format, mmap load, write,
// append, tombstone, and compaction.
//
// The ResidentArrayStore is the bridge between the SQLite `vectors`
// table (source of truth) and the ResidentVectorArray that the
// BruteForceIndex (and MIH) scan. Its job:
//
//   • Maintain a packed, fixed-stride contiguous byte file (§4.2)
//     so that loading the array is a single OS read (or mmap),
//     not N per-row SQLite fetches.
//   • Expose a ResidentVectorArray to the search engine via snapshot().
//   • Accept append / tombstone operations that update both the
//     in-memory array and the sidecar atomically enough for crash
//     recovery (the SQLite table is always the authoritative source
//     of truth; the sidecar can be regenerated from it).
//   • Compact (rewrite) the sidecar when the tombstone ratio exceeds
//     a configurable threshold.
//
// On-disk format (arch spec §4.2): see VecSidecarFormat.swift.
//
// mmap load: on Apple platforms, Swift Data(contentsOf:.mappedIfSafe)
// is used to memory-map the sidecar read-only. On platforms where mmap
// is unavailable, a heap copy is used instead. Both paths produce
// bit-identical scan results; mmap is an optimisation, not a semantic
// (arch spec §4.3).
//
// The SQLite `vectors` table is always the source of truth. The sidecar
// is a regenerable cache. The ResidentArrayStore exposes
// `rebuild(from:generations:)` to regenerate the sidecar from the table
// when needed (e.g. after crash recovery or first open); the generation
// stamp it takes is written into the header so the next open can tell
// the array from one built under another serving generation.
//
// LAYOUT: every write path keeps each model's slots together, so a scan
// scoped to one model walks that model's runs and no other slots. A rebuild
// or compaction groups the slots by model (one run per model); an appended
// batch is grouped by model before it lands (at most one run per model);
// tombstoning leaves the layout alone. Interleaved single appends scatter a
// model over many runs, and `needsCompaction()` answers that, like a high
// tombstone ratio, by compacting.
//
// WRITE-AMORTISATION POLICY:
//   Rewriting the whole sidecar per write is O(N) bytes, so a bulk import of
//   N vectors would cost O(N²) bytes written. Two amortised paths avoid it:
//
//   • appendBatch(records:) — extends the in-memory array with all N records
//     in one pass and writes the sidecar EXACTLY ONCE. Bulk import drives
//     this, so a batch of N costs one sidecar write, not N.
//
//   • appendBatchDeferred(records:) — the write-behind path. It
//     mutates the in-memory array and sets `isDirty` WITHOUT writing the
//     sidecar. The caller (VectorStore) flushes via `flush()` at a quiesce
//     point (close, explicit flush, or a batch boundary). A process killed
//     before the flush loses only the sidecar cache: the `vectors` table
//     still holds every row, and the next open detects the live-count
//     mismatch and rebuilds the sidecar from the table. Crash safety is
//     therefore a property of the table, the single durable source.
//
//   `append(key:bytes:)` (immediate-write) is the eager path for callers
//   that want persistence per write.
//
// Thread-safety: each actor serialises its own in-memory mutations and I/O.
// Other stores or processes may write the same sidecar; per-write temp names
// keep their writes separate; cleanup probes owners before removing per-write temps.

import Foundation
import Synchronization
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import MootProductIdentity
import OSLog

// MARK: - ResidentArrayStore

/// Manages the packed `.vec` sidecar file and the in-memory
/// ResidentVectorArray it backs.
///
/// Consumers of the search engine hold a reference to a BruteForceIndex
/// (or MIHIndex) and call `build(from:)` with the array vended by this
/// store's `snapshot()` method, or follow the store's `residentCell` to read
/// the live array without holding a copy of it. The store is the single owner
/// of the mutable array; an index holding a snapshot sees it as read-only.
///
/// Design principle: the store is not a search engine. It stores bytes
/// and vends arrays. The BruteForceIndex does the scanning.
public actor ResidentArrayStore {

    // MARK: - Configuration

    /// URL of the `.vec` sidecar file on disk.
    public let sidecarURL: URL

    /// The compaction threshold: when (tombstoned / total) > threshold,
    /// compact() is called automatically after the next write.
    public let compactionThreshold: Double

    // MARK: - State

    /// The cell that owns the current in-memory resident array. The store is
    /// its only writer; a `BruteForceIndex` that follows the cell reads it
    /// without holding a second reference between searches, so appends grow
    /// the buffers in place (see `ResidentArrayCell`).
    public nonisolated let residentCell: ResidentArrayCell

    /// The current in-memory resident array. Assigning replaces it wholesale
    /// and clears the key index; the in-place append path mutates the cell
    /// directly and maintains the key index itself.
    var array: ResidentVectorArray {
        get { residentCell.read() }
        set {
            residentCell.replace(newValue)
            keyIndex = nil
        }
    }

    /// True while `array.storage` may be a slice of the memory-mapped sidecar
    /// (`load()` hydrates it that way). Appending in place to mapped bytes
    /// writes into the read-only mapping and faults (SIGBUS), so the first
    /// in-place append after a load copies the storage to the heap once. Set
    /// by `load()`; cleared by that copy and by the paths that build a fresh
    /// array from records (`rebuild`, `compact`). Assignments that reuse the
    /// current storage (tombstoning) leave it set.
    var storageMayBeMapped = false
    /// Live slots by full key, built on first use after any wholesale
    /// replacement of `array` (load, eager write, compaction) and maintained
    /// by the in-place paths, so a tombstone by key costs the key's slots,
    /// not a scan of every slot.
    var keyIndex: [VectorRecordKey: [Int]]?

    /// The serving-generation registry the array was built under, written into
    /// the sidecar header on every persist and read back on load. Set by
    /// `rebuild(from:generations:)`; `append`, `tombstone` and `compact` carry
    /// it forward.
    var generationStamp: GenerationStamp = [:]

    /// Count of on-disk sidecar writes performed in this store's lifetime.
    ///
    /// Incremented once per `persist` call, the funnel every eager sidecar
    /// write goes through (rebuild, append, appendBatch, tombstone, compact,
    /// flush). Exposed for test assertions only: the
    /// import-scale regression test asserts a bulk ingest of N vectors costs
    /// O(batches) sidecar writes, not O(N). Callers must not drive application
    /// logic from this value.
    var sidecarWriteCount: Int = 0

    /// True when the in-memory array has diverged from the on-disk sidecar.
    ///
    /// Set by `appendBatchDeferred` (write-behind path) and cleared by
    /// `flush`. Crash safety is unaffected: the SQLite `vectors` table is the
    /// durable source of truth, and `VectorStore._ensureIndexBuilt` rebuilds
    /// the sidecar from the table whenever its generation stamp or its live
    /// count (counted from the loaded tombstone bitmap) disagrees with the
    /// table. A dirty in-memory array that is never flushed
    /// (process killed mid-batch) is simply discarded on the next open; the
    /// table-rebuild path reconstructs it. See the file header policy note.
    var isDirty: Bool = false

    // MARK: - Init

    /// Create or open a ResidentArrayStore backed by `sidecarURL`.
    ///
    /// The store starts with an empty array and does not read the sidecar;
    /// call `load()` to hydrate it from disk. If the file does not exist,
    /// the first eager write creates it.
    ///
    /// - Parameters:
    ///   - sidecarURL: path to the .vec file.
    ///   - kind: the VectorKind for vectors in this store.
    ///   - stride: bytes per vector slot (32 for binary).
    ///   - compactionThreshold: tombstone ratio that triggers compaction.
    public init(
        sidecarURL: URL,
        kind: VectorKind = .binary,
        stride: UInt32 = 32,
        compactionThreshold: Double = kDefaultTombstoneCompactionThreshold
    ) {
        self.sidecarURL = sidecarURL
        self.compactionThreshold = compactionThreshold
        // Start with an empty array; load() must be called to hydrate.
        self.residentCell = ResidentArrayCell(ResidentVectorArray.empty(kind: kind, stride: stride))
    }

    #if DEBUG
    /// Number of `appendBatchDeferred` calls in which one of the moved-out
    /// buffers (storage, keys, tombstones) was still shared with another
    /// holder, so the append copied it. Test instrumentation: appends to an
    /// array nobody else references must leave this at zero.
    var deferredAppendCopyCount = 0
    #endif
}
