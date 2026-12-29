// NumericVectorFixtures.swift
//
// The arguments InMemoryNumericComparisonTests runs: the golden integer and float
// vectors, and the NaN bit patterns paired row by operand.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

/// The golden vectors from the S-261 brief, then three extras: an integer one
/// above a float it rounds to, a fraction one ulp above 1, and 2^53+2 equal to
/// its float.
let goldenVectors: [NumericVector] = [
    NumericVector(name: "int 2^53+1 > float 2^53", integer: 9_007_199_254_740_993, float: 9_007_199_254_740_992.0, relation: 1),
    NumericVector(name: "int 2^53-1 < float 2^53", integer: 9_007_199_254_740_991, float: 9_007_199_254_740_992.0, relation: -1),
    NumericVector(name: "int 2^53 = float 2^53", integer: 9_007_199_254_740_992, float: 9_007_199_254_740_992.0, relation: 0),
    NumericVector(name: "int MAX < float 2^63", integer: .max, float: 9_223_372_036_854_775_808.0, relation: -1),
    NumericVector(name: "int MIN = float -2^63", integer: .min, float: -9_223_372_036_854_775_808.0, relation: 0),
    NumericVector(name: "int MIN+1 > float -2^63", integer: .min + 1, float: -9_223_372_036_854_775_808.0, relation: 1),
    NumericVector(name: "int MAX > float 2^63 nextDown", integer: .max, float: (9_223_372_036_854_775_808.0).nextDown, relation: 1),
    NumericVector(name: "int MIN > float -2^63 nextDown", integer: .min, float: (-9_223_372_036_854_775_808.0).nextDown, relation: 1),
    NumericVector(name: "int -2^53-1 < float -2^53", integer: -9_007_199_254_740_993, float: -9_007_199_254_740_992.0, relation: -1),
    NumericVector(name: "int 1 = float 1", integer: 1, float: 1.0, relation: 0),
    NumericVector(name: "int 1 < float 1.5", integer: 1, float: 1.5, relation: -1),
    NumericVector(name: "int -1 > float -1.5", integer: -1, float: -1.5, relation: 1),
    NumericVector(name: "int 0 = float -0", integer: 0, float: -0.0, relation: 0),
    NumericVector(name: "int 0 = float +0", integer: 0, float: 0.0, relation: 0),
    NumericVector(name: "int MAX < float +inf", integer: .max, float: .infinity, relation: -1),
    NumericVector(name: "int MIN > float -inf", integer: .min, float: -.infinity, relation: 1),
    NumericVector(name: "extra: int 2^62+1 > float 2^62", integer: 4_611_686_018_427_387_905, float: 4_611_686_018_427_387_904.0, relation: 1),
    NumericVector(name: "extra: int 1 < float 1+ulp", integer: 1, float: 1.0 + Double.ulpOfOne, relation: -1),
    NumericVector(name: "extra: int 2^53+2 = float 2^53+2", integer: 9_007_199_254_740_994, float: 9_007_199_254_740_994.0, relation: 0),
]

/// The NaN bit patterns: quiet NaNs of both signs, with and without extra
/// payload bits, and a positive signalling NaN.
private let nanBitPatterns: [(name: String, bits: UInt64)] = [
    ("+quiet", 0x7FF8_0000_0000_0000),
    ("-quiet", 0xFFF8_0000_0000_0000),
    ("+quiet payload", 0x7FF8_0000_0000_0001),
    ("-quiet payload", 0xFFF8_0000_0000_00AB),
    ("+signalling", 0x7FF0_0000_0000_0001),
]

/// Every row NaN paired with every operand NaN: 25 pairs, so each sign and
/// payload appears in the row role and in the operand or member role.
let nanPairs: [NaNPair] = nanBitPatterns.flatMap { row in
    nanBitPatterns.map { other in
        NaNPair(
            name: "row \(row.name), operand \(other.name)",
            row: Double(bitPattern: row.bits),
            other: Double(bitPattern: other.bits)
        )
    }
}
