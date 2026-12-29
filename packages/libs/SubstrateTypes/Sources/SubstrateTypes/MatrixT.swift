// MatrixT.swift
// Kept whole past 150 lines: init, init(entries:), increment, reset and readWire write private(set) entries.
//
// Temporal causality matrix T per cookbook § 6.4.
//
// T is a sparse 3D array indexed by
//   (source_field_value, target_field_value, lag_bucket)
// where source_field_value and target_field_value are compound
// (field, value) pairs, and lag_bucket is an index in 0..7
// corresponding to the log-spaced minute thresholds
// {1, 2, 4, 8, 16, 32, 64, 128} per cookbook § 6.4.
//
// Each cell counts the number of times a row with the source
// (field, value) preceded a row with the target (field, value)
// by approximately `lag_bucket` minutes, where "approximately" is
// the half-open interval [2^bucket, 2^(bucket+1)) minutes for
// buckets 0..6 and [128, 256) for bucket 7.
//
// T is asymmetric in its first two index pairs. T[(i,vi),(j,vj),L]
// is NOT the same as T[(j,vj),(i,vi),L]; the former counts (i,vi)
// preceding (j,vj), the latter counts (j,vj) preceding (i,vi).
// This is the substrate's primitive for distinguishing
// co-activation from causation.
//
// Update schedule: T is updated weekly by the dreaming daemon
// per cookbook § 6.4. Update pass iterates pairs of audit-log
// rows (a, b) where 0 < (b.capture_time - a.capture_time) < 256
// minutes, computes lag_bucket = log2_bucket(time_diff_minutes),
// and increments T for every cross-product of (field, value)
// pairs from row a × row b.
//
// Decay: T HAS decay (cookbook § 6.8 table). Half-life: 90 days
// (faster than O because causal patterns drift faster than
// co-occurrence patterns).
//
// Storage estimate: cookbook § 6.4 gives ~200-500 KB per estate.

import Foundation

/// Sparse temporal causality matrix T (cookbook § 6.4). Entries are kept
/// sorted by packed key. Updates and `init(entries:)` drop zero cells;
/// wire decoding preserves them.
public struct MatrixT: Sendable, Equatable {

    /// Sorted (by key.packed ascending) list of stored cells.
    public private(set) var entries: [(key: CausalityKey, count: Int64)]

    /// Creates an empty matrix.
    public init() {
        self.entries = []
    }

    /// Explicit Equatable conformance. Tuple fields prevent
    /// Swift from auto-deriving the synthesized `==`.
    public static func == (lhs: MatrixT, rhs: MatrixT) -> Bool {
        guard lhs.entries.count == rhs.entries.count else { return false }
        for i in 0..<lhs.entries.count {
            if lhs.entries[i].key != rhs.entries[i].key { return false }
            if lhs.entries[i].count != rhs.entries[i].count { return false }
        }
        return true
    }

    /// Builds a matrix from unsorted entries. Duplicate keys are summed
    /// and zero cells are dropped.
    public init(entries: [(key: CausalityKey, count: Int64)]) {
        let sorted = entries.sorted { $0.key < $1.key }
        var deduped: [(key: CausalityKey, count: Int64)] = []
        for entry in sorted {
            if let last = deduped.last, last.key == entry.key {
                deduped[deduped.count - 1] = (last.key, last.count &+ entry.count)
            } else {
                deduped.append(entry)
            }
        }
        self.entries = deduped.filter { $0.count != 0 }
    }

    // MARK: - Update rules

    /// Adds `delta` to one cell. Inserts the cell when absent and removes
    /// it when the sum reaches zero. A zero delta is a no-op.
    public mutating func increment(_ key: CausalityKey, by delta: Int64) {
        guard delta != 0 else { return }
        var lo = 0
        var hi = entries.count
        while lo < hi {
            let mid = (lo + hi) / 2
            let mk = entries[mid].key
            if mk == key {
                let newCount = entries[mid].count &+ delta
                if newCount == 0 {
                    entries.remove(at: mid)
                } else {
                    entries[mid] = (mk, newCount)
                }
                return
            }
            if mk < key { lo = mid + 1 } else { hi = mid }
        }
        entries.insert((key, delta), at: lo)
    }

    /// Removes every cell.
    public mutating func reset() {
        entries.removeAll(keepingCapacity: true)
    }

    // MARK: - Canonical wire form
    //
    // u32 LE count of entries, then for each entry:
    //   key.packed as u64 LE, count as i64 LE.

    /// Appends the canonical wire form (see the MARK block above) to `bytes`.
    public func writeWire(into bytes: inout [UInt8]) {
        let n = UInt32(entries.count)
        for i in 0..<4 { bytes.append(UInt8((n >> (i * 8)) & 0xFF)) }
        for entry in entries {
            let k = entry.key.packed
            for i in 0..<8 { bytes.append(UInt8((k >> (i * 8)) & 0xFF)) }
            let c = UInt64(bitPattern: entry.count)
            for i in 0..<8 { bytes.append(UInt8((c >> (i * 8)) & 0xFF)) }
        }
    }

    /// Parses the canonical wire form, validating its length and key ranges.
    /// Decoded keys must be strictly ascending; duplicates and descending keys
    /// throw distinct `MatrixWireError` cases. Zero counts and reserved bits
    /// 0–23 are accepted; reserved bits do not participate in key comparisons.
    public static func readWire(_ bytes: [UInt8]) throws(MatrixWireError) -> MatrixT {
        guard bytes.count >= 4 else { throw .lengthMismatch }
        var n: UInt32 = 0
        for i in 0..<4 { n |= UInt32(bytes[i]) << (i * 8) }
        guard let entryCount = Int(exactly: n) else { throw .lengthMismatch }
        // Validate the declared size before reserving storage or indexing entries.
        let (payloadBytes, productOverflow) = entryCount.multipliedReportingOverflow(by: 16)
        let (expected, sumOverflow) = payloadBytes.addingReportingOverflow(4)
        guard !productOverflow, !sumOverflow, bytes.count == expected else {
            throw .lengthMismatch
        }
        var entries: [(key: CausalityKey, count: Int64)] = []
        entries.reserveCapacity(entryCount)
        var off = 4
        for _ in 0..<entryCount {
            var ku: UInt64 = 0
            for i in 0..<8 { ku |= UInt64(bytes[off + i]) << (i * 8) }
            off += 8
            var cu: UInt64 = 0
            for i in 0..<8 { cu |= UInt64(bytes[off + i]) << (i * 8) }
            off += 8
            let sourceField = UInt8((ku >> 56) & 0xFF)
            let sourceValue = UInt8((ku >> 48) & 0xFF)
            let targetField = UInt8((ku >> 40) & 0xFF)
            let targetValue = UInt8((ku >> 32) & 0xFF)
            let lagBucket = UInt8((ku >> 24) & 0xFF)
            // The key initializer traps on invalid lanes; wire input must throw.
            guard sourceField < 64, sourceValue < 64, targetField < 64,
                  targetValue < 64, lagBucket < 8 else { throw .fieldOutOfRange }
            let key = CausalityKey(sourceField: sourceField, sourceValue: sourceValue,
                                   targetField: targetField, targetValue: targetValue,
                                   lagBucket: lagBucket)
            // Compare decoded keys, not wire words: decoding drops reserved bits.
            if let previous = entries.last?.key {
                if key == previous { throw .duplicateKey }
                if key < previous { throw .unsortedKeys }
            }
            entries.append((key, Int64(bitPattern: cu)))
        }
        var out = MatrixT()
        out.entries = entries
        return out
    }
}

// MARK: - Properties
//
//   asymmetric:        T[(i,vi),(j,vj),L] is distinct from
//                      T[(j,vj),(i,vi),L]; both can be queried
//                      independently.
//   bucket-discrete:   lagBucket monotone in minutes; bucket
//                      indices are 0..7.
//   range-bounded:     applyPair with lagMinutes < 1 or >= 256
//                      is a no-op (no entries created).
//   canonical-order:   entries sorted by key.packed ascending.
//
// MARK: - Cookbook references
//   § 6.4   Temporal causality matrix T definition and update rule
//   § 6.8   Matrix decay table (T half-life = 90 days)
//   § 7.1   Estate graph edges weighted by T counts and lag
//   § 15.1  Dreaming daemon rule 9: weekly T-matrix incremental update
