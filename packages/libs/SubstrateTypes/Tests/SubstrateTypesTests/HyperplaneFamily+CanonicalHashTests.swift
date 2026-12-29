// HyperplaneFamily+CanonicalHashTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HyperplaneFamilyTests {

    @Test("canonicalHash is stable and seed-sensitive")
    func canonicalHashStableAndSensitive() {
        let seedA = [UInt8](repeating: 0x01, count: 32)
        let a1 = HyperplaneFamily.generate(seed: seedA, blockIndex: 1, inputBitLength: 64)
        let a2 = HyperplaneFamily.generate(seed: seedA, blockIndex: 1, inputBitLength: 64)
        let b = HyperplaneFamily.generate(seed: [UInt8](repeating: 0x02, count: 32),
                                          blockIndex: 1, inputBitLength: 64)
        #expect(a1.canonicalHash() == a2.canonicalHash())
        #expect(a1.canonicalHash() != b.canonicalHash())
    }
}
