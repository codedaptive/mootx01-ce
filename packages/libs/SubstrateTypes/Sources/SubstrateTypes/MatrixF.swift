// MatrixF.swift
//
// Field-presence matrix F per cookbook § 6.1.
//
// F is a dense 2D array indexed by (field_index, bit_position),
// counting the number of rows in the estate where each
// (field, bit) is set. v0.36 has 36 fields × 6 bits = 216 cells.
//
// Storage: flat [Int64] of length 216, indexed
// `field_index * BITS_PER_FIELD + bit_position`.
//
// Update rule (cookbook § 6.1):
//   On row capture, for each (field, bit_position) where the
//   row's bitmap has the bit set, F[field, bit] += 1.
//   On row expunge of an active row, F[field, bit] -= 1.
//   On mutate, the delta is the difference between old and new
//   bit-presence states.
//
// Decay: F does NOT decay (cookbook § 6.8 table). It is a
// population statistic; halving it would lose information.

import Foundation

/// Field-presence matrix F (cookbook § 6.1). Counts, per (field, bit), the
/// rows in which that bit is set.
public struct MatrixF: Sendable, Equatable {

    // The 36×6 row layout has a canonical home in RowBitmaps. MatrixF
    // aliases these constants so they are defined in one place. The values
    // match RowBitmaps by definition, since both describe the cookbook §2.3
    // layout. These are aliases, not checks: nothing here asserts equality.
    /// Fields per row (36 at v0.36).
    public static let fieldCount = RowBitmaps.fieldCount       // 36
    /// Bits per field (6).
    public static let bitsPerField = RowBitmaps.bitsPerField   // 6
    /// Total cells (216).
    public static let cellCount = RowBitmaps.totalBits         // 216

    /// Flat storage. cells[field * 6 + bit] = count of rows where
    /// that bit is set in field's encoding.
    public private(set) var cells: [Int64]

    /// Creates a matrix with every count zero.
    public init() {
        self.cells = [Int64](repeating: 0, count: Self.cellCount)
    }

    /// Creates a matrix from exactly `cellCount` counts. Traps otherwise.
    public init(cells: [Int64]) {
        precondition(cells.count == Self.cellCount,
                     "MatrixF requires exactly \(Self.cellCount) cells")
        self.cells = cells
    }

    // MARK: - Indexing

    /// Flat index of `(field, bit)`. Traps when either is out of range.
    @inlinable
    public static func cellIndex(field: Int, bit: Int) -> Int {
        precondition((0..<fieldCount).contains(field),
                     "field index \(field) out of range")
        precondition((0..<bitsPerField).contains(bit),
                     "bit position \(bit) out of range")
        return field * bitsPerField + bit
    }

    /// Count at `(field, bit)`. The setter writes the cell directly.
    public subscript(field: Int, bit: Int) -> Int64 {
        get { return cells[Self.cellIndex(field: field, bit: bit)] }
        set { cells[Self.cellIndex(field: field, bit: bit)] = newValue }
    }

    // MARK: - Update rules

    /// Apply a row's bitmap-tier presence to the matrix.
    /// `delta` is +1 on capture, -1 on expunge. For mutate, call
    /// twice: once with -1 against the old bitmap, once with +1
    /// against the new bitmap.
    ///
    /// Takes a `BitVector216` (the dense 216-bit view), so the call
    /// allocates no closure. The field/bit layout is defined in `RowBitmaps`.
    public mutating func applyRow(delta: Int64,
                                   bitVector: BitVector216) {
        guard delta != 0 else { return }
        for field in 0..<Self.fieldCount {
            for bit in 0..<Self.bitsPerField {
                if bitVector.bit(field: field, bit: bit) {
                    cells[Self.cellIndex(field: field, bit: bit)] &+= delta
                }
            }
        }
    }

    /// Total number of bit-presences recorded across all cells.
    /// Useful as a sanity check (should equal N_rows times the
    /// average bits-set-per-row).
    public var totalCount: Int64 {
        var sum: Int64 = 0
        for c in cells { sum &+= c }
        return sum
    }

    /// Zeroes every cell.
    public mutating func reset() {
        for i in 0..<Self.cellCount { cells[i] = 0 }
    }
}

// MARK: - Properties
//
//   linearity:   applyRow with delta=k followed by applyRow with
//                delta=-k restores the original matrix exactly: &+=
//                wraps instead of trapping, so the cancellation holds
//                modulo 2^64 even if a cell overflows.
//   monotone-on-capture: with only delta=+1 applications, every
//                cell is non-negative.
//   reset-idempotent: reset() applied twice equals reset() applied
//                once.
//
// MARK: - Cookbook references
//   § 6.1   Field-presence matrix F definition
//   § 6.8   Matrix decay table (F: half-life None)
//   Preamble  Constitutional core (invariants I-1 through I-30)
