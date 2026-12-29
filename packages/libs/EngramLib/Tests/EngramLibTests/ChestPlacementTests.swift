// ChestPlacementTests.swift
//
// Covers ChestPlacement: the pinned key vectors (shared with the Rust port,
// held in EngramLibTests+Fixtures.swift), the permutation, deal and rangeIndex.

import Testing
import SubstrateTypes
@testable import EngramLib

extension EngramLibTests {

    // MARK: - Chest placement key (ADR-026), vectors shared with the Rust port

    @Test("morton key: pinned vector, all-zero and all-one fingerprints")
    func mortonKeyVectors() {
        #expect(ChestPlacement.key(Self.vecFingerprint).words == Self.vecKey)
        #expect(ChestPlacement.key(Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)).words == [UInt64](repeating: 0, count: 8))
        let ones = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
        #expect(ChestPlacement.key(ones).words == [UInt64](repeating: .max, count: 8))
    }

    @Test("morton key: one fingerprint bit sets exactly its two key bits; the permutation is a bijection")
    func mortonKeySingleBit() {
        // Bit 0 of the fingerprint lands at key bit 0 (ordering A) and at key
        // bit 2j+1 where permutation(j) == 0 (ordering B): j = 55, so word 1 bit 16.
        let one = Fingerprint256(block0: 1 << 63, block1: 0, block2: 0, block3: 0)
        #expect(ChestPlacement.key(one).words == [0x8000000000000000, 0x0000000000010000, 0, 0, 0, 0, 0, 0])
        #expect(ChestPlacement.permutation(55) == 0)
        #expect(Set((0..<256).map(ChestPlacement.permutation)).count == 256)
    }

    @Test("deal and range index: sorted keys cut at the fill, binary search finds the range")
    func dealAndRangeIndex() {
        let ranges = ChestPlacement.deal(sortedKeys: Array(0..<10), fill: 4)
        #expect(ranges.map { [$0.low, $0.high, $0.count] } == [[0, 3, 4], [4, 7, 4], [8, 9, 2]])
        #expect(ChestPlacement.rangeIndex(of: 5, in: ranges) == 1)
        #expect(ChestPlacement.rangeIndex(of: 9, in: ranges) == 2)
        #expect(ChestPlacement.rangeIndex(of: 11, in: ranges) == nil)
        #expect(ChestPlacement.deal(sortedKeys: [Int](), fill: 4).isEmpty)
        #expect(ChestPlacement.capacity == 500 && ChestPlacement.fill == 250)
    }

    @Test("rangeIndex is nil below the first range and in a gap between ranges")
    func rangeIndexBelowAndInGapIsNil() {
        let ranges = ChestPlacement.deal(sortedKeys: [10, 11, 20, 21], fill: 2)
        #expect(ranges.map { [$0.low, $0.high] } == [[10, 11], [20, 21]])
        #expect(ChestPlacement.rangeIndex(of: 5, in: ranges) == nil)
        #expect(ChestPlacement.rangeIndex(of: 15, in: ranges) == nil)
        #expect(ChestPlacement.rangeIndex(of: 10, in: ranges) == 0)
        #expect(ChestPlacement.rangeIndex(of: 21, in: ranges) == 1)
    }
}
