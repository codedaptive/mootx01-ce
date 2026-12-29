import Foundation

extension ResidentVectorArray {
    // MARK: - Computed slot counts

    /// Number of live (non-tombstoned) slots in this array.
    ///
    /// Counted from the tombstone bitmap, one slot at a time (O(count)).
    /// Used by VectorStore stale detection (`_ensureIndexBuilt`) to compare
    /// the sidecar live count against the table's serving-generation
    /// binary-row count — both represent the number of live serving records,
    /// so a match means the sidecar is up-to-date.
    ///
    /// Recomputed on each call.
    public var liveCount: UInt32 {
        var live: UInt32 = 0
        for i in 0..<Int(count) {
            let w = i / 64
            let b = i % 64
            let dead = w < tombstones.count && (tombstones[w] >> UInt64(b)) & 1 == 1
            if !dead { live += 1 }
        }
        return live
    }

    // MARK: - Tombstone check

    /// True if slot at index i has been tombstoned (logically deleted).
    ///
    /// Bit i lives in tombstones[i/64] at position i%64 (0 = LSB),
    /// consistent with the canonical bit-numbering of arch spec §0.1.
    public func isTombstoned(_ i: Int) -> Bool {
        let word = i / 64
        let bit  = i % 64
        guard word < tombstones.count else { return false }
        return (tombstones[word] >> bit) & 1 == 1
    }

    // MARK: - Slot accessor

    /// Return the raw bytes for slot i as a subarray.
    ///
    /// Returns nil if i is out of bounds or tombstoned. The bytes
    /// are a copy; the caller may read them without holding a
    /// reference to this array.
    public func vectorBytes(at i: Int) -> [UInt8]? {
        guard i >= 0 && i < Int(count) else { return nil }
        guard !isTombstoned(i) else { return nil }
        // Offset from storage.startIndex — storage may be a non-zero-based
        // Data slice (mmap'd sidecar region whose startIndex is the byte
        // offset into the file, not 0). Zero-based arithmetic traps on
        // non-zero-based slices.
        let base = storage.startIndex
        let start = base + i * Int(stride)
        let end   = start + Int(stride)
        guard end <= storage.endIndex else { return nil }
        return [UInt8](storage[start..<end])
    }
}
