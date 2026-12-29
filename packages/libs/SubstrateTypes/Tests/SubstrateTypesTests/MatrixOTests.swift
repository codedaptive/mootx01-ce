// MatrixOTests.swift
//
// Per-type suite for MatrixO (co-occurrence matrix) + CooccurrenceKey.
// Mirrors the Rust `matrix_o/tests.rs` set, among them:
// empty_matrix_zero_counts, increment_and_query,
// apply_row_diagonal_and_pairs, apply_row_inverse_clears,
// entries_sorted_by_packed_key, wire_round_trip. empty_matrix_zero_counts is
// in MatrixO+AccessTests and the apply_row ones in MatrixO+ApplyRowTests.

import Testing
@testable import SubstrateTypes

@Suite("MatrixO co-occurrence matrix")
struct MatrixOTests {

    @Test("increment then query; reaching zero drops the cell")
    func incrementAndQuery() {
        var o = MatrixO()
        let k = CooccurrenceKey(fieldI: 3, valueI: 2, fieldJ: 5, valueJ: 4)
        o.increment(k, by: 5)
        #expect(o.count(k) == 5)
        o.increment(k, by: -3)
        #expect(o.count(k) == 2)
        o.increment(k, by: -2)
        #expect(o.count(k) == 0)
        #expect(o.entryCount == 0)   // dropped when zero
    }

    @Test("entries stay sorted by packed key")
    func entriesSortedByPackedKey() {
        var o = MatrixO()
        o.increment(CooccurrenceKey(fieldI: 5, valueI: 3, fieldJ: 5, valueJ: 3), by: 1)
        o.increment(CooccurrenceKey(fieldI: 0, valueI: 1, fieldJ: 0, valueJ: 1), by: 1)
        o.increment(CooccurrenceKey(fieldI: 5, valueI: 3, fieldJ: 0, valueJ: 1), by: 1)
        let packed = o.entries.map { $0.key.packed }
        #expect(packed == packed.sorted())
    }

    private func wire(keys: [UInt32]) -> [UInt8] {
        var bytes: [UInt8] = (0..<4).map { UInt8((UInt32(keys.count) >> ($0 * 8)) & 0xFF) }
        for key in keys {
            bytes += (0..<4).map { UInt8((key >> ($0 * 8)) & 0xFF) }
            bytes += [1, 0, 0, 0, 0, 0, 0, 0]
        }
        return bytes
    }

    @Test("wire rejects every out-of-range key lane", arguments: [
        UInt32(64) << 24, UInt32(64) << 16, UInt32(64) << 8, UInt32(64),
    ])
    func wireFieldOutOfRange(key: UInt32) {
        #expect(throws: MatrixWireError.fieldOutOfRange) {
            _ = try MatrixO.readWire(wire(keys: [key]))
        }
    }

    @Test("wire rejects descending decoded keys")
    func wireUnsortedKeys() {
        #expect(throws: MatrixWireError.unsortedKeys) {
            _ = try MatrixO.readWire(wire(keys: [1, 0]))
        }
    }

    @Test("wire rejects duplicate decoded keys")
    func wireDuplicateKey() {
        #expect(throws: MatrixWireError.duplicateKey) {
            _ = try MatrixO.readWire(wire(keys: [1, 1]))
        }
    }

    @Test("wire reports length errors before allocating entries")
    func wireLengthMismatch() {
        let valid = wire(keys: [1])
        let invalid: [[UInt8]] = [[], [0, 0, 0], Array(valid.dropLast()), valid + [0],
                                  [0xFF, 0xFF, 0xFF, 0xFF]]
        for bytes in invalid {
            #expect(throws: MatrixWireError.lengthMismatch) {
                _ = try MatrixO.readWire(bytes)
            }
        }
    }

    @Test("wire preserves empty matrices and zero counts")
    func wirePermittedValues() throws {
        #expect(try MatrixO.readWire([0, 0, 0, 0]) == MatrixO())
        var bytes = wire(keys: [0x3F3F3F3F])
        bytes.replaceSubrange(8..<16, with: repeatElement(UInt8(0), count: 8))
        let matrix = try MatrixO.readWire(bytes)
        #expect(matrix.entryCount == 1)
        #expect(matrix.entries[0].count == 0)
    }

    @Test("wire encoding round-trips (positive and negative counts)")
    func wireRoundTrip() throws {
        var o = MatrixO()
        o.increment(CooccurrenceKey(fieldI: 0, valueI: 1, fieldJ: 5, valueJ: 3), by: 42)
        o.increment(CooccurrenceKey(fieldI: 10, valueI: 5, fieldJ: 20, valueJ: 4), by: -17)
        var bytes = [UInt8]()
        o.writeWire(into: &bytes)
        let back = try MatrixO.readWire(bytes)
        #expect(back == o)
    }
}
