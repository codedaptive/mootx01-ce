// HyperplaneFamily+GenerateTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HyperplaneFamilyTests {

    @Test("generation is deterministic for a fixed seed")
    func deterministicGeneration() {
        let seed = [UInt8](repeating: 0xAB, count: 32)
        let f1 = HyperplaneFamily.generate(seed: seed, blockIndex: 0,
                                           inputBitLength: 192, density: 1.0)
        let f2 = HyperplaneFamily.generate(seed: seed, blockIndex: 0,
                                           inputBitLength: 192, density: 1.0)
        #expect(f1 == f2)
    }

    @Test("different seeds produce different families")
    func differentSeedsDiffer() {
        let seedA = [UInt8](repeating: 0xAB, count: 32)
        let seedB = [UInt8](repeating: 0xCD, count: 32)
        let fa = HyperplaneFamily.generate(seed: seedA, blockIndex: 0,
                                           inputBitLength: 64, density: 1.0)
        let fb = HyperplaneFamily.generate(seed: seedB, blockIndex: 0,
                                           inputBitLength: 64, density: 1.0)
        #expect(fa != fb)
    }

    /// Characterization: pins the canonical hash of a generated family so any
    /// change to SplitMix64 seeding, draw order or mask layout fails here.
    @Test func generatePinnedHashForRepeatedSeed() {
        let f = HyperplaneFamily.generate(seed: [UInt8](repeating: 0xAB, count: 32),
                                          blockIndex: 0, inputBitLength: 192, density: 1.0)
        #expect(f.canonicalHash() == 0x45c85376f4d966ef)
    }

    /// Characterization: a seed with distinct bytes defends the little-endian
    /// byte order that SplitMix64::new reads each 8-byte word with.
    @Test func generatePinnedHashForSequentialSeed() {
        let seed: [UInt8] = (0..<32).map { UInt8($0) }
        let f = HyperplaneFamily.generate(seed: seed, blockIndex: 0,
                                          inputBitLength: 192, density: 1.0)
        #expect(f.canonicalHash() == 0xbc8f018d4cdb2e9f)
    }
}
