// BitVector216.swift

import Foundation

// MARK: - BitVector216

/// Dense 216-bit view for field-presence consumers (e.g. MatrixF).
///
/// Two initializers serve two distinct use-cases:
///
/// `init(rowBitmaps:)` — builds a BitVector216 from a live substrate
/// row. Each of the 36 fields' 6-bit values is read via
/// `RowBitmaps.field(_:)`, which correctly extracts the named-field
/// positions defined in cookbook §2.3/§2.4/§2.5. Because the real
/// bitmap fields only occupy bits 0–27/0–27/0–41 of their Int64
/// columns respectively, the 72-bit logical grid is never reached in
/// practice and no real data is lost. Use this path when updating
/// MatrixF from row-capture/expunge events.
///
/// `init(presenceBytes:)` — builds a BitVector216 from a raw 27-byte
/// (216-bit) presence pattern where bit at absolute index
/// `field * 6 + bit` is packed at `bytes[pos/8]`, bit `pos%8`
/// (LSB-first). This is the layout used by the harness vector format
/// (cookbook §6.1 / HARNESS_REFERENCE §2.3) for `field_presence_matrix_f`
/// conformance cases. Use this path when consuming raw presence data
/// from the harness, network wire, or any source that supplies the
/// full abstract 36×6 grid — including bits at field positions 10,
/// 11, 22, 23, 34, 35 (absolute bits 60–71, 132–143, 204–215), which
/// `init(rowBitmaps:)`
/// cannot round-trip through the RowBitmaps Int64 columns.
public struct BitVector216: Sendable, Hashable {

    /// Number of presence bits: 36 fields × 6 bits.
    public static let bitCount = RowBitmaps.totalBits
    /// Bytes needed to hold `bitCount` bits, packed LSB-first.
    public static let byteCount = (bitCount + 7) / 8  // 27 bytes

    @usableFromInline internal let storage: [UInt8]

    /// Initialise from a live substrate row. Reads the 6-bit value of
    /// each of the 36 fields via `RowBitmaps.field(_:)` and maps each
    /// set bit to its absolute position `field * 6 + bit`. Correct for
    /// row-data consumers (capture / expunge / mutate delta against
    /// MatrixF). The absolute positions 60–71, 132–143 and 204–215
    /// (fields 10/11, 22/23 and 34/35) map to reserved or nonexistent
    /// column bits, so they are zero for any conforming row (cookbook
    /// §2.3 bits 28–63 reserved, §2.4 bits 28–63 reserved for the
    /// drawer layout, §2.5 bits 42–63 reserved).
    @inlinable
    public init(rowBitmaps: RowBitmaps) {
        var s = [UInt8](repeating: 0, count: Self.byteCount)
        for field in 0..<RowBitmaps.fieldCount {
            let v = rowBitmaps.field(field)
            for b in 0..<RowBitmaps.bitsPerField where ((v >> b) & 1) == 1 {
                let abs = field * RowBitmaps.bitsPerField + b
                s[abs / 8] |= UInt8(1 << (abs % 8))
            }
        }
        self.storage = s
    }

    /// Initialise from a raw 27-byte presence pattern (216 bits packed
    /// LSB-first). Bit at absolute index `pos = field * 6 + bit` is
    /// stored at `bytes[pos / 8]`, bit `pos % 8`. This is the canonical
    /// layout for the `bit_presence` field in harness vector cases for
    /// `field_presence_matrix_f` (cookbook §6.1). Use this path when
    /// building a BitVector216 from raw presence data — in particular
    /// when the presence pattern may have bits set at positions 60–71,
    /// 132–143 or 204–215 (fields 10/11, 22/23, 34/35) that cannot be
    /// encoded in a
    /// RowBitmaps value.
    ///
    /// Precondition: `presenceBytes.count == BitVector216.byteCount` (27).
    @inlinable
    public init(presenceBytes: [UInt8]) {
        precondition(presenceBytes.count == Self.byteCount,
                     "BitVector216.init(presenceBytes:): must be exactly \(Self.byteCount) bytes")
        self.storage = presenceBytes
    }

    /// Bit at absolute index 0..<216.
    @inlinable
    public func bit(at index: Int) -> Bool {
        precondition(index >= 0 && index < Self.bitCount,
                     "BitVector216.bit: index out of range")
        return (storage[index / 8] >> UInt8(index % 8)) & 1 == 1
    }

    /// Bit at (field, bit) — convenience for the consumer that
    /// thinks in row-bitmap coordinates rather than absolute index.
    @inlinable
    public func bit(field: Int, bit: Int) -> Bool {
        return self.bit(at: field * RowBitmaps.bitsPerField + bit)
    }
}
