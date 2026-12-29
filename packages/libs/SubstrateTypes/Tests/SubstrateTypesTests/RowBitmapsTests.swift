// RowBitmapsTests.swift
//
// Per-type suite for RowBitmaps (cookbook §2.3 /
// §2.4 / §2.5 row bitmap layout). The Rust mirror is
// packages/libs/SubstrateTypes/rust/src/row_bitmaps.rs.
// This suite asserts the contract from source: layout constants,
// 6-bit field access, (field,bit) predicate and fieldValues enumeration.
// The dense BitVector216 view is tested in BitVector216Tests.swift.

import Testing
@testable import SubstrateTypes

@Suite("RowBitmaps + BitVector216")
struct RowBitmapsTests {

    @Test("layout constants describe the 36×6 = 216 cookbook §2.3 grid")
    func layoutConstants() {
        #expect(RowBitmaps.fieldCount == 36)
        #expect(RowBitmaps.bitsPerField == 6)
        #expect(RowBitmaps.bitmapsCount == 3)
        #expect(RowBitmaps.fieldsPerBitmap == 12)
        #expect(RowBitmaps.totalBits == 216)
        #expect(RowBitmaps.fieldValueMask == 0x3F)
    }

    @Test("field(_:) reads the 6-bit value from the right bitmap column")
    func fieldReadsSixBitValue() {
        // field 0 → adjective low 6 bits; field 12 → operational low 6;
        // field 24 → provenance low 6.
        let rb = RowBitmaps(adjective: 0x2A, operational: 0x15, provenance: 0x3F)
        #expect(rb.field(0) == 0x2A)
        #expect(rb.field(12) == 0x15)
        #expect(rb.field(24) == 0x3F)
    }

    @Test("field 10 extracts the sign bit without sign extension in each column")
    func field10SignExtensionFix() {
        let rb = RowBitmaps(adjective: Int64.min, operational: Int64.min, provenance: Int64.min)
        #expect(rb.field(10) == 8)
        #expect(rb.field(22) == 8)
        #expect(rb.field(34) == 8)
    }

    @Test("bit(field:bit:) reflects individual bits of a field value")
    func bitReflectsFieldBits() {
        let rb = RowBitmaps(adjective: 0b101, operational: 0, provenance: 0)
        #expect(rb.bit(field: 0, bit: 0))
        #expect(!rb.bit(field: 0, bit: 1))
        #expect(rb.bit(field: 0, bit: 2))
    }

    @Test("fieldValues enumerates all 36 fields in index order")
    func fieldValuesEnumeratesAll() {
        let rb = RowBitmaps(adjective: 0x07, operational: 0, provenance: 0)
        let fvs = rb.fieldValues()
        #expect(fvs.count == 36)
        #expect(fvs[0].field == 0)
        #expect(fvs[0].value == 0x07)
        #expect(fvs[1].value == 0)
    }

    @Test("zero RowBitmaps has every field clear")
    func zeroIsClear() {
        let z = RowBitmaps.zero
        for f in 0..<RowBitmaps.fieldCount { #expect(z.field(f) == 0) }
    }
}
