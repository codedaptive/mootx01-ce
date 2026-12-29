// compareFloats.swift
//
// A comparison helper of the dataset sort order (datasetSortCompare.swift).

import Foundation

/// Floats: by value; NaN after every number, NaNs by bit pattern; -0.0
/// before +0.0 (equal by value, ordered so the two stay distinct values).
func compareFloats(_ x: Double, _ y: Double) -> Int {
    if x.isNaN || y.isNaN {
        if x.isNaN && y.isNaN { return threeWay(x.bitPattern, y.bitPattern) }
        return x.isNaN ? 1 : -1
    }
    if x < y { return -1 }
    if x > y { return 1 }
    // Equal by value: only ±0.0 can differ in bits.
    return threeWay(x.sign == .minus ? 0 : 1, y.sign == .minus ? 0 : 1)
}
