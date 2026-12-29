// SessionDistanceTests.swift
//
// Covers session distance at the maximum Hamming distance, 256,
// against the static API.

import Testing
import SubstrateTypes
@testable import EngramLib

@Suite("Session distance")
struct SessionDistanceTests {
    @Test("session distance of bit-inverse engrams is 256 and equals the static distance")
    func sessionDistanceInverseMatchesStatic() {
        let a = Engram.zero
        let b = Engram(blocks: .max, .max, .max, .max)
        let session = EngramLib.session()
        #expect(session.distance(a, b) == 256)
        #expect(session.distance(a, b) == EngramLib.distance(a, b))
    }
}
