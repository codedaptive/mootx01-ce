// HyperplaneFamily+BlockFamiliesTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HyperplaneFamilyTests {

    /// Twin of `block_families_are_independent` in the Rust hyperplane/tests.rs.
    @Test("blockFamilies builds four independent canonical-width families")
    func blockFamiliesAreIndependent() {
        let seed = [UInt8](repeating: 0x42, count: 32)
        let fams = HyperplaneFamily.blockFamilies(baseSeed: seed)
        #expect(fams.map(\.inputBitLength) == [192, 64, 64, 64])
        #expect(fams.map(\.blockIndex) == [0, 1, 2, 3])
        for family in fams {
            #expect(family.planes.count == 64)
            #expect(family.planes.allSatisfy { $0.bitLength == family.inputBitLength })
        }
        #expect(Set(fams.map { $0.canonicalHash() }).count == 4)
    }
}
