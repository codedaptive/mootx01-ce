// ThreeDBitTensorTests.swift
//
// Per-type suite for ThreeDBitTensor (bit-sliced 3D hot-path tensor,
// cookbook §4.1). Like the Rust `bit_tensor/tests.rs` tests, this suite and
// ThreeDBitTensor+ScansTests cover slice and scan mask byte lengths, capacity
// growth, value round-trips, bit access, field-equals scans, and match enumeration.

import Testing
@testable import SubstrateTypes

@Suite("ThreeDBitTensor bit-sliced tensor")
struct ThreeDBitTensorTests {

    @Test("setValue / valueAt round-trips a 6-bit value")
    func valueRoundTrip() {
        var t = ThreeDBitTensor(rowCount: 8)
        t.setValue(row: 3, field: 12, value: 0b101010)   // 42
        #expect(t.valueAt(row: 3, field: 12) == 42)
        // unset cells read zero
        #expect(t.valueAt(row: 0, field: 0) == 0)
        #expect(t.valueAt(row: 3, field: 11) == 0)
    }

    @Test("each bit position is addressable independently")
    func bitLevelAccess() {
        var t = ThreeDBitTensor(rowCount: 4)
        t.setBit(row: 1, field: 5, bit: 2, on: true)
        #expect(t.bitSet(row: 1, field: 5, bit: 2))
        #expect(!t.bitSet(row: 1, field: 5, bit: 0))
        #expect(t.valueAt(row: 1, field: 5) == 0b100)
        t.setBit(row: 1, field: 5, bit: 2, on: false)
        #expect(!t.bitSet(row: 1, field: 5, bit: 2))
    }

    @Test("reserveCapacity grows row count and preserves existing data")
    func reserveCapacityPreservesData() {
        var t = ThreeDBitTensor(rowCount: 4)
        t.setValue(row: 1, field: 0, value: 21)
        t.reserveCapacity(64)
        #expect(t.rowCount == 64)
        #expect(t.valueAt(row: 1, field: 0) == 21)   // preserved
        #expect(t.valueAt(row: 40, field: 0) == 0)   // new rows clear
    }

    /// (rows, bytes per slice): 36 bits -> 5, 72 -> 9, 288 -> 36, 108 -> 14.
    @Test("slice byte lengths match ceil(rows * 36 / 8) for small row counts")
    func sliceByteLengthsForSmallRowCounts() {
        for (rows, bytesPerSlice) in [(1, 5), (2, 9), (8, 36), (3, 14)] {
            let t = ThreeDBitTensor(rowCount: rows)
            #expect(t.rowCount == rows)
            #expect(t.slices.count == ThreeDBitTensor.bitsPerField)
            for slice in t.slices {
                #expect(slice.count == bytesPerSlice, "rows = \(rows)")
            }
            #expect(t.byteSize == 6 * bytesPerSlice, "rows = \(rows)")
        }
    }

    /// reserveCapacity zero-extends every slice and keeps existing cells.
    @Test("reserveCapacity grows slices and preserves cells")
    func reserveCapacityGrowsSlicesAndPreservesCells() {
        var t = ThreeDBitTensor(rowCount: 2)
        t.setValue(row: 1, field: 35, value: 63)
        t.reserveCapacity(8)
        #expect(t.rowCount == 8)
        for slice in t.slices {
            #expect(slice.count == 36)
        }
        #expect(t.byteSize == 216)
        #expect(t.valueAt(row: 1, field: 35) == 63)
        #expect(t.valueAt(row: 7, field: 0) == 0)
        // Shrinking request is a no-op.
        t.reserveCapacity(1)
        #expect(t.rowCount == 8)
    }
}
