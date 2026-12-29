// CentroidRevisionBytesTests.swift
//
// The container-centroid fold hashes each source's coefficients as text.
// These tests pin the coefficient identity bytes to the joined decimal bit
// patterns used for stored revisions. Twin of Rust
// `centroid_arctic::revision_bytes_tests`.

import Testing
@testable import GeniusLocusKit

@Suite("Centroid revision bytes")
struct CentroidRevisionBytesTests {

    @Test("the coefficient identity bytes are the joined decimal bit patterns")
    func identityBytesMatchTheStringFormula() {
        let rows: [[Float]] = [
            [0, -0.0, 1, -1, .infinity, -.infinity, .nan, .leastNonzeroMagnitude, .greatestFiniteMagnitude, 0.1],
            [], [3.25], [Float(bitPattern: 0xFFFF_FFFF), Float(bitPattern: 10), Float(bitPattern: 9)],
        ]
        for case let sample in [rows, [], [[]], [[Float(0)]]] {
            let expected = sample.flatMap { $0.map { String($0.bitPattern) } }.joined(separator: ",")
            #expect(GeniusLocusKit.coefficientIdentityBytes(sample) == Array(expected.utf8))
        }
    }

}
