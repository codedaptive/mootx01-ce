// ThreeDBitTensor.swift
//
// Three-dimensional bit-sliced tensor per cookbook § 4.1.
//
// The substrate's hot path is a 3D binary tensor with axes:
//
//   axis 0 (row):     up to N_rows rows (typical 1M)
//   axis 1 (field):   36 fields across the three bitmap columns
//   axis 2 (bit):     6 bits per field (the I-15 field-width floor)
//
// Layout: bit-sliced by axis-2-bit. Cookbook § 4.1 (I-18) specifies
// one slice per (field, bit position) over rows; this type instead keeps
// one slice per bit position with fields interleaved, as follows. For each
// bit position b ∈ {0..5}, we keep a Bitmap of N_rows × 36 bits,
// where row r's field f has its b-th bit at offset r·36 + f.
// Storage is six Bitmaps (one per bit position), each of size
// ceil(N_rows · 36 / 8) bytes.
//
// Scan operations: a query like "rows where field 12 has value
// 5" decomposes into per-bit predicates (bit0=1, bit1=0, bit2=1).
// The current implementation tests one row at a time inside each of
// the six bit-slice passes, so a scan costs O(N_rows) bit tests. It
// does not process 64 rows per machine word.
//
// Memory cost (1M rows × 36 fields × 6 bits): 27 MB (about 25.8 MiB).
// Within the LPDDR5 working-set budget of Apple silicon and well within
// cache hierarchies for ~10K row sub-scans.
//
// Used by:
//   § 4.1 cookbook   3D bit-tensor definition (this file)
//   § 4.2 cookbook   Memory-mapped working set (consumer)

import Foundation

/// Bit-sliced 3D tensor of row × field × bit cells for the substrate
/// hot path. Each row holds 36 six-bit fields. Storage is six bit-slices,
/// one per bit position, all sharing the same row-major bit offset.
public struct ThreeDBitTensor: Sendable {
    /// Fields per row: the 36 six-bit fields across the three
    /// RowBitmaps columns.
    public static let fieldCount = 36
    /// Bits per field value. Values run 0..63.
    public static let bitsPerField = 6

    /// Number of rows the slices currently cover. Grown by
    /// `reserveCapacity(_:)`, never shrunk.
    public private(set) var rowCount: Int
    /// Six bit-slices, one per bit position [0..5]. Each slice is
    /// a flat byte buffer of length ceil(rowCount * 36 / 8).
    public var slices: [[UInt8]]

    /// Creates a zeroed tensor covering `rowCount` rows. Traps unless
    /// `rowCount` is positive.
    public init(rowCount: Int) {
        precondition(rowCount > 0, "rowCount must be positive")
        self.rowCount = rowCount
        let bitsPerSlice = rowCount * Self.fieldCount
        let bytesPerSlice = (bitsPerSlice + 7) / 8
        self.slices = Array(repeating: Array(repeating: 0, count: bytesPerSlice),
                            count: Self.bitsPerField)
    }

    // ---- Cell-level access ----

    /// Read the value (0..63) at (row, field).
    public func valueAt(row: Int, field: Int) -> UInt8 {
        precondition(row >= 0 && row < rowCount, "row out of range")
        precondition(field >= 0 && field < Self.fieldCount, "field out of range")
        var v: UInt8 = 0
        for b in 0..<Self.bitsPerField {
            if bitSet(row: row, field: field, bit: b) {
                v |= UInt8(1 << b)
            }
        }
        return v
    }

    /// Write the value (0..63) at (row, field). MUST be < 64
    /// (invariant I-15: 6-bit field width).
    public mutating func setValue(row: Int, field: Int, value: UInt8) {
        precondition(row >= 0 && row < rowCount, "row out of range")
        precondition(field >= 0 && field < Self.fieldCount, "field out of range")
        precondition(value < 64, "value must fit in 6 bits (I-15)")
        for b in 0..<Self.bitsPerField {
            let bitOn = (value >> b) & 1 == 1
            setBit(row: row, field: field, bit: b, on: bitOn)
        }
    }

    // ---- Bit-level helpers ----

    /// Reads bit `bit` of the slice holding (row, field). Bounds are
    /// checked only by the array subscript.
    @inlinable
    public func bitSet(row: Int, field: Int, bit: Int) -> Bool {
        let bitIndex = row * Self.fieldCount + field
        let byteIndex = bitIndex / 8
        let bitInByte = bitIndex % 8
        return (slices[bit][byteIndex] >> bitInByte) & 1 == 1
    }

    /// Sets or clears bit `bit` of the slice holding (row, field).
    public mutating func setBit(row: Int, field: Int, bit: Int, on: Bool) {
        let bitIndex = row * Self.fieldCount + field
        let byteIndex = bitIndex / 8
        let bitInByte = bitIndex % 8
        if on {
            slices[bit][byteIndex] |= UInt8(1 << bitInByte)
        } else {
            slices[bit][byteIndex] &= ~UInt8(1 << bitInByte)
        }
    }

    // ---- Capacity management ----

    /// Expand the tensor to `newRowCount` rows. Slice buffers are
    /// extended with zero bytes and `rowCount` is updated. No-op if
    /// `newRowCount` ≤ current `rowCount`. Existing data preserved.
    public mutating func reserveCapacity(_ newRowCount: Int) {
        guard newRowCount > rowCount else { return }
        let bitsPerSlice = newRowCount * Self.fieldCount
        let bytesPerSlice = (bitsPerSlice + 7) / 8
        for b in 0..<Self.bitsPerField {
            slices[b].append(contentsOf:
                Array(repeating: 0, count: bytesPerSlice - slices[b].count))
        }
        rowCount = newRowCount
    }

    /// Total bytes held by the six bit-slice buffers.
    public var byteSize: Int {
        return slices.reduce(0) { $0 + $1.count }
    }
}
