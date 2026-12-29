// MatrixO.swift
// Kept whole past 150 lines: init, init(entries:), increment, reset and readWire write private(set) entries.
//
// Co-occurrence matrix O per cookbook § 6.3.
//
// O is a sparse 4D array indexed by
//   (field_i, value_i, field_j, value_j)
// counting the number of rows where field_i takes value v_i AND
// field_j takes value v_j. v0.36 has 36 fields × 6 values per
// field × 36 fields × 6 values per field = ~46K potential cells;
// typical estate sparsity is 5-10%.
//
// Storage: sorted vector of (CooccurrenceKey, Int64) entries. The
// [(Key, Int64)] array keeps iteration canonical (lex-sorted on key)
// and serialization deterministic across languages.
//
// Symmetry note: the cookbook does NOT require O[(i,vi),(j,vj)] ==
// O[(j,vj),(i,vi)]. Co-occurrence is conceptually symmetric, but
// the update rule iterates (i, j) ordered pairs, so each unordered
// pair contributes to TWO cells (one with (i,j), one with (j,i)).
// Implementations may optimize by storing only one and inferring
// the other, but the reference stores both for clarity and
// directness.
//
// Decay: O HAS decay (cookbook § 6.8 table). Half-life: 365 days.
// Decay is applied lazily by the dreaming daemon via `MatrixDecay`
// (SubstrateML), not in this type.
//
// Storage estimate: ~5K populated cells × (4 bytes packed key + 8 bytes
//                   Int64 count) = ~60 KB at v0.36 (well within bitmap-tier budget).

import Foundation

/// Sparse co-occurrence matrix O (cookbook § 6.3). Entries are kept
/// sorted by packed key. Updates and `init(entries:)` drop zero cells;
/// wire decoding preserves them.
public struct MatrixO: Sendable, Equatable {

    /// Sorted (by key.packed ascending) list of stored cells.
    public private(set) var entries: [(key: CooccurrenceKey, count: Int64)]

    /// Creates an empty matrix.
    public init() {
        self.entries = []
    }

    /// Explicit Equatable conformance: the canonical entries are
    /// always sorted by `key.packed`, so a pairwise comparison
    /// suffices. Tuple fields prevent Swift from auto-deriving
    /// the synthesized `==`.
    public static func == (lhs: MatrixO, rhs: MatrixO) -> Bool {
        guard lhs.entries.count == rhs.entries.count else { return false }
        for i in 0..<lhs.entries.count {
            if lhs.entries[i].key != rhs.entries[i].key { return false }
            if lhs.entries[i].count != rhs.entries[i].count { return false }
        }
        return true
    }

    /// Builds a matrix from unsorted entries. Duplicate keys are summed
    /// and zero cells are dropped.
    public init(entries: [(key: CooccurrenceKey, count: Int64)]) {
        // Sort and dedupe defensively.
        let sorted = entries.sorted { $0.key < $1.key }
        var deduped: [(key: CooccurrenceKey, count: Int64)] = []
        for entry in sorted {
            if let last = deduped.last, last.key == entry.key {
                deduped[deduped.count - 1] = (last.key, last.count &+ entry.count)
            } else {
                deduped.append(entry)
            }
        }
        // Drop zeros to keep canonical form.
        self.entries = deduped.filter { $0.count != 0 }
    }

    // MARK: - Update rules

    /// Increment one cell by `delta`. If the cell does not exist
    /// and delta != 0, insert it. If incrementing brings the cell
    /// to zero, remove it.
    public mutating func increment(_ key: CooccurrenceKey, by delta: Int64) {
        guard delta != 0 else { return }
        // Binary-search insert position.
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
    //   key.packed as u32 LE, count as i64 LE.

    /// Appends the canonical wire form (see the MARK block above) to `bytes`.
    public func writeWire(into bytes: inout [UInt8]) {
        let n = UInt32(entries.count)
        for i in 0..<4 { bytes.append(UInt8((n >> (i * 8)) & 0xFF)) }
        for entry in entries {
            let k = entry.key.packed
            for i in 0..<4 { bytes.append(UInt8((k >> (i * 8)) & 0xFF)) }
            let c = UInt64(bitPattern: entry.count)
            for i in 0..<8 { bytes.append(UInt8((c >> (i * 8)) & 0xFF)) }
        }
    }

    /// Parses the canonical wire form, validating its length and key ranges.
    /// Decoded keys must be strictly ascending; duplicates and descending keys
    /// throw distinct `MatrixWireError` cases. Zero counts are accepted.
    public static func readWire(_ bytes: [UInt8]) throws(MatrixWireError) -> MatrixO {
        guard bytes.count >= 4 else { throw .lengthMismatch }
        var n: UInt32 = 0
        for i in 0..<4 { n |= UInt32(bytes[i]) << (i * 8) }
        guard let entryCount = Int(exactly: n) else { throw .lengthMismatch }
        // Validate the declared size before reserving storage or indexing entries.
        let (payloadBytes, productOverflow) = entryCount.multipliedReportingOverflow(by: 12)
        let (expected, sumOverflow) = payloadBytes.addingReportingOverflow(4)
        guard !productOverflow, !sumOverflow, bytes.count == expected else {
            throw .lengthMismatch
        }
        var entries: [(key: CooccurrenceKey, count: Int64)] = []
        entries.reserveCapacity(entryCount)
        var off = 4
        for _ in 0..<entryCount {
            var k: UInt32 = 0
            for i in 0..<4 { k |= UInt32(bytes[off + i]) << (i * 8) }
            off += 4
            var cu: UInt64 = 0
            for i in 0..<8 { cu |= UInt64(bytes[off + i]) << (i * 8) }
            off += 8
            let fieldI = UInt8((k >> 24) & 0xFF)
            let valueI = UInt8((k >> 16) & 0xFF)
            let fieldJ = UInt8((k >> 8) & 0xFF)
            let valueJ = UInt8(k & 0xFF)
            // The key initializer traps on invalid lanes; wire input must throw.
            guard fieldI < 64, valueI < 64, fieldJ < 64, valueJ < 64 else {
                throw .fieldOutOfRange
            }
            let key = CooccurrenceKey(fieldI: fieldI, valueI: valueI,
                                      fieldJ: fieldJ, valueJ: valueJ)
            if let previous = entries.last?.key {
                if key == previous { throw .duplicateKey }
                if key < previous { throw .unsortedKeys }
            }
            entries.append((key, Int64(bitPattern: cu)))
        }
        var out = MatrixO()
        out.entries = entries
        return out
    }
}

// MARK: - Properties
//
//   canonical-order:  entries always sorted by key.packed ascending.
//   zero-drop:        cells reaching count == 0 are removed.
//   delta-symmetric:  applyRow(delta=k, p) followed by applyRow(delta=-k, p)
//                     restores the state from before the first call (modulo
//                     wrap on overflow).
//   wire-determinism: same entries in same order ⇒ same bytes.
//
// MARK: - Cookbook references
//   § 6.3   Co-occurrence matrix O definition and update rule
//   § 6.8   Matrix decay table (O half-life = 365 days)
//   § 8.9   NMF latent factors (consumes O as input)
//   § 7.1   Estate graph edges weighted by O counts
