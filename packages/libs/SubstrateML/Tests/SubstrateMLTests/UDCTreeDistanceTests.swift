// UDCTreeDistanceTests.swift
//
// Unit tests of `UDCTreeDistance` (UDCTreeDistance.swift).

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

extension LatticeDistanceTests {
    @Test("identical UDC codes have zero distance")
    func udcIdenticalZero() {
        #expect(UDCTreeDistance.distance("004.42", "004.42") == 0.0)
    }

    @Test("no common prefix: 004 vs 37 clamped to 1.0")
    func udcNoCommonPrefix() {
        // lcp = "", raw = 3 + 2 = 5, divisor = max(3,2) = 3.
        // The raw formula gives 5/3 ≈ 1.667, but UDCTreeDistance clamps to
        // [0, 1] before returning because CompositeDistance.distance requires
        // latticeDistance ∈ [0, 1] (enforced via precondition at line 57-60
        // of CompositeDistance.swift). After the clamp, the result is 1.0.
        let d = UDCTreeDistance.distance("004", "37")
        #expect(d == 1.0, "clamped to [0,1]: raw 5/3 ≈ 1.667 → 1.0")
    }

    @Test("no common prefix equal length: 'abc' vs 'xyz' clamped to 1.0")
    func udcNoCommonPrefixEqualLengthClamped() {
        // Two strings with no common prefix and equal length produce raw = 2.0
        // (the maximum of the unnormalized formula: (n-0)+(n-0)/n = 2).
        // After clamping, must return 1.0, not 2.0. Feeding 2.0 into
        // CompositeDistance would trip its precondition(latticeDistance <= 1.0).
        let d = UDCTreeDistance.distance("abc", "xyz")
        #expect(d == 1.0, "no-common-prefix equal-length must clamp to 1.0, not 2.0")
    }

    @Test("UDC distance is bounded to [0, 1] for pairs with shared prefix")
    func udcBoundedUnit() {
        // Pairs where d ∈ [0.0, 1.0] (shared prefix keeps raw ≤ max_len).
        // Note: pairs with no common prefix and len_a ≠ len_b can produce
        // d > 1.0 per the glref formula — those are excluded from this check.
        let pairs: [(String, String)] = [
            ("004.42", "004.5"),  // d = 0.5
            ("", "004"),          // max=3, raw=3, d=1.0
            ("004.42", ""),       // max=6, raw=6, d=1.0
            ("004", "004.42"),    // lcp="004", raw=0+3=3, max=6, d=0.5
            ("004.42", "004.42"), // identical → 0.0
        ]
        for (a, b) in pairs {
            let d = UDCTreeDistance.distance(a, b)
            #expect(d >= 0.0 && d <= 1.0, "d=\(d) for (\(a), \(b)) is out of [0,1]")
        }
    }

    @Test("two empty UDC strings have zero distance")
    func udcEmptyStrings() {
        #expect(UDCTreeDistance.distance("", "") == 0.0)
    }
}
