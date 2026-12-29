// RowBitmaps.swift
//

//
// The substrate's row-level adjective/operational/provenance
// bitmap layout, made explicit as a value type. The 36/6/3 layout
// constants live here and nowhere else.
//
// Storage is three Int64 columns: 192 bits per row (cookbook §2.1).
// Each holds named bit-fields at specific positions (§2.3 / §2.4 / §2.5).
// BitVector216 is the abstract 36-field × 6-bit presence grid used for
// matrix-F indexing. RowBitmaps carries only part of that grid (SPEC I-3):
//
//     adjective    fields  0..<12  → adjective_bitmap  (bits 0–27 used,
//                                    bits 28–63 reserved per §2.3)
//     operational  fields 12..<24  → operational_bitmap (bits 0–27 used
//                                    by the drawer layout, bits 28–63
//                                    reserved per §2.4)
//     provenance   fields 24..<36  → provenance_bitmap  (bits 0–41 used,
//                                    bits 42–63 reserved per §2.5)
//
// The named fields occupy specific ranges, not a uniform 12 × 6-bit grid.
// RowBitmaps.field(idx) reads six-bit slices of each Int64: only four bits
// of fields 10, 22 and 34 fit, and fields 11, 23 and 35 are absent (SPEC I-3).
// The named row fields use only bits 0–27/0–27/0–41. For the full abstract
// 216-bit grid, use BitVector216(presenceBytes:) directly.

import Foundation

/// One row's adjective, operational and provenance bitmaps as three
/// Int64 columns (192 bits, cookbook §2.1). These carry part of the abstract
/// BitVector216 grid (SPEC I-3). Field reads go through `field(_:)`.
public struct RowBitmaps: Sendable, Hashable, Codable {

    // MARK: Layout constants — single source of truth.

    /// Abstract fields across the three columns.
    public static let fieldCount       = 36
    /// Bits per field value.
    public static let bitsPerField     = 6
    /// Number of Int64 columns.
    public static let bitmapsCount     = 3
    /// Fields held by each column.
    public static let fieldsPerBitmap  = 12          // 36 / 3
    /// Abstract BitVector216 grid: 36 × 6 = 216 cells, not the 192 storage bits.
    public static let totalBits        = 216         // 36 * 6
    /// Mask for one 6-bit field value.
    public static let fieldValueMask: Int64 = 0x3F   // (1 << 6) - 1

    /// Adjective column: fields 0..<12.
    public let adjective:   Int64
    /// Operational column: fields 12..<24.
    public let operational: Int64
    /// Provenance column: fields 24..<36.
    public let provenance:  Int64

    /// Creates a bitmap from the three Int64 columns.
    @inlinable
    public init(adjective: Int64, operational: Int64, provenance: Int64) {
        self.adjective = adjective
        self.operational = operational
        self.provenance = provenance
    }

    /// All three columns zero: every field reads as 0.
    public static let zero = RowBitmaps(adjective: 0, operational: 0, provenance: 0)

    // MARK: 6-bit field value access.

    /// Returns the 6-bit value of field `idx` in 0..<36.
    @inlinable
    public func field(_ idx: Int) -> UInt8 {
        precondition(idx >= 0 && idx < Self.fieldCount,
                     "RowBitmaps.field: index out of range")
        let bitmap: Int64
        let localField: Int
        if idx < Self.fieldsPerBitmap {
            bitmap = adjective;   localField = idx
        } else if idx < 2 * Self.fieldsPerBitmap {
            bitmap = operational; localField = idx - Self.fieldsPerBitmap
        } else {
            bitmap = provenance;  localField = idx - 2 * Self.fieldsPerBitmap
        }
        let shift = localField * Self.bitsPerField
        // Guard against out-of-range shift: field 11 in each column has
        // shift=66, which lies past the 64-bit width. Field 10 has shift=60,
        // so its bits 64-65 fall outside the Int64. Bits 60-63 are reserved in
        // adjective (§2.3) / operational (§2.4); bits 42-63 are reserved in
        // provenance (§2.5). The correct result for shift=66 is 0.
        //
        // Swift's `>>` is a smart shift: a shift of 64 or more yields 0, so
        // this guard is not what prevents a wrong result. It keeps the zero
        // explicit. The masking operator `&>>` must not be used here, because
        // it reduces the shift amount modulo 64 (`UInt64 &>> 66` is
        // `UInt64 &>> 2`).
        if shift >= 64 { return 0 }
        // Cast bitmap to UInt64 before right-shifting: Int64.>> is arithmetic
        // (sign-extending), which bleeds the sign bit into field bits when bit 63
        // is set. E.g. Int64.min >> 60 gives 0xFFFFFFFFFFFFFFF8 (arithmetic) and
        // 0xFFFFFFFFFFFFFFF8 & 0x3F = 0x38 = 56 instead of the correct 0x8 = 8.
        // Casting to UInt64 makes the shift logical (zero-filling).
        let ubm = UInt64(bitPattern: bitmap)
        return UInt8((ubm >> shift) & UInt64(Self.fieldValueMask))
    }

    /// Returns whether the `bit`-th bit of field `fieldIdx` is
    /// set (fieldIdx in 0..<36, bit in 0..<6).
    @inlinable
    public func bit(field fieldIdx: Int, bit: Int) -> Bool {
        precondition(bit >= 0 && bit < Self.bitsPerField,
                     "RowBitmaps.bit: bit index out of range")
        return (self.field(fieldIdx) >> bit) & 1 == 1
    }

    /// Yields all (field, value) pairs in field-index order. Used
    /// by MatrixO updates and by the harness for canonical
    /// iteration.
    public func fieldValues() -> [(field: UInt8, value: UInt8)] {
        var out: [(UInt8, UInt8)] = []
        out.reserveCapacity(Self.fieldCount)
        for f in 0..<Self.fieldCount {
            out.append((UInt8(f), self.field(f)))
        }
        return out
    }

    /// Dense 216-bit view, suitable for matrix-update consumers.
    @inlinable
    public func bitVector() -> BitVector216 {
        return BitVector216(rowBitmaps: self)
    }
}
