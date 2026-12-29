// HyperplaneTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HyperplaneFamilyTests {

    /// Twin of `hyperplane_wire_shape` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneWireShape() throws {
        let plane = Hyperplane(positiveMask: [5], negativeMask: [2], bitLength: 3)
        let json = try JSONEncoder().encode(plane)
        let wire = try #require(try JSONSerialization.jsonObject(with: json) as? NSDictionary)
        let expected: NSDictionary = ["positiveMask": [5], "negativeMask": [2], "bitLength": 3]
        #expect(wire == expected)
        #expect(try JSONDecoder().decode(Hyperplane.self, from: json) == plane)
    }

    @Test("sign is positive when the +1 entries outweigh the -1 entries")
    func signPositiveWhenMajorityAligned() {
        // +1 at bits 0,1,2,3; -1 at bit 4.
        let h = Hyperplane(positiveMask: [0b0000_1111],
                           negativeMask: [0b0001_0000],
                           bitLength: 5)
        // input with bits 0..3 set, bit 4 unset → 4 pos, 0 neg → true
        #expect(h.sign(over: [0b0000_1111]))
        // input with only bit 4 set → 0 pos, 1 neg → false
        #expect(!h.sign(over: [0b0001_0000]))
    }
}
