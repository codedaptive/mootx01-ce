// MatrixTTests.swift
//
// Per-type suite for MatrixT (temporal causality matrix) + CausalityKey.
// Mirrors the Rust `matrix_t/tests.rs` set, among them:
// lag_bucket_boundaries, apply_pair_creates_cross_product,
// apply_pair_out_of_range_is_noop, asymmetric_storage, wire_round_trip.
// The first three are in MatrixT+LagBucketsTests and MatrixT+ApplyPairTests.

import Testing
@testable import SubstrateTypes

@Suite("MatrixT temporal causality matrix")
struct MatrixTTests {

    @Test("storage is asymmetric: (a→b) and (b→a) are distinct cells")
    func asymmetricStorage() {
        var t = MatrixT()
        let keyAB = CausalityKey(sourceField: 0, sourceValue: 1,
                                 targetField: 5, targetValue: 3, lagBucket: 2)
        let keyBA = CausalityKey(sourceField: 5, sourceValue: 3,
                                 targetField: 0, targetValue: 1, lagBucket: 2)
        t.increment(keyAB, by: 3)
        #expect(t.count(keyAB) == 3)
        #expect(t.count(keyBA) == 0)   // distinct cell
    }

    private func wire(keys: [UInt64]) -> [UInt8] {
        var bytes: [UInt8] = (0..<4).map { UInt8((UInt32(keys.count) >> ($0 * 8)) & 0xFF) }
        for key in keys {
            bytes += (0..<8).map { UInt8((key >> ($0 * 8)) & 0xFF) }
            bytes += [1, 0, 0, 0, 0, 0, 0, 0]
        }
        return bytes
    }

    @Test("wire rejects out-of-range key lanes and lag", arguments: [
        UInt64(64) << 56, UInt64(64) << 48, UInt64(64) << 40,
        UInt64(64) << 32, UInt64(8) << 24,
    ])
    func wireFieldOutOfRange(key: UInt64) {
        #expect(throws: MatrixWireError.fieldOutOfRange) {
            _ = try MatrixT.readWire(wire(keys: [key]))
        }
    }

    @Test("wire rejects descending decoded keys")
    func wireUnsortedKeys() {
        #expect(throws: MatrixWireError.unsortedKeys) {
            _ = try MatrixT.readWire(wire(keys: [UInt64(1) << 24, 0]))
        }
    }

    @Test("wire rejects duplicate keys after discarding reserved bits", arguments: [
        [UInt64(0), UInt64(0)], [0, 1], [1, 0],
    ])
    func wireDuplicateKey(keys: [UInt64]) {
        // Different wire keys can decode to the same key: bits 0–23 are reserved.
        #expect(throws: MatrixWireError.duplicateKey) {
            _ = try MatrixT.readWire(wire(keys: keys))
        }
    }

    @Test("wire reports length errors before allocating entries")
    func wireLengthMismatch() {
        let valid = wire(keys: [0])
        let invalid: [[UInt8]] = [[], [0, 0, 0], Array(valid.dropLast()), valid + [0],
                                  [0xFF, 0xFF, 0xFF, 0xFF]]
        for bytes in invalid {
            #expect(throws: MatrixWireError.lengthMismatch) {
                _ = try MatrixT.readWire(bytes)
            }
        }
    }

    @Test("wire accepts reserved bits and preserves empty matrices and zero counts")
    func wirePermittedValues() throws {
        #expect(try MatrixT.readWire([0, 0, 0, 0]) == MatrixT())
        var bytes = wire(keys: [0x3F3F3F3F07FFFFFF])
        bytes.replaceSubrange(12..<20, with: repeatElement(UInt8(0), count: 8))
        let matrix = try MatrixT.readWire(bytes)
        #expect(matrix.entryCount == 1)
        #expect(matrix.entries[0].key.packed == 0x3F3F3F3F07000000)
        #expect(matrix.entries[0].count == 0)
    }

    @Test("wire encoding round-trips (positive and negative counts)")
    func wireRoundTrip() throws {
        var t = MatrixT()
        t.increment(CausalityKey(sourceField: 0, sourceValue: 1,
                                 targetField: 2, targetValue: 3, lagBucket: 0), by: 42)
        t.increment(CausalityKey(sourceField: 10, sourceValue: 5,
                                 targetField: 20, targetValue: 4, lagBucket: 7), by: -17)
        var bytes = [UInt8]()
        t.writeWire(into: &bytes)
        let back = try MatrixT.readWire(bytes)
        #expect(back == t)
    }
}
