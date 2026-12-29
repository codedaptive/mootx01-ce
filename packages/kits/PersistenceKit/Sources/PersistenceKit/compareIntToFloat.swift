// compareIntToFloat.swift
//
// A comparison helper of the dataset sort order (datasetSortCompare.swift).

import Foundation

/// Int against float by exact value, with no lossy Int64-to-Double cast
/// (Double(2^53 + 1) == 2^53, which made the old comparison intransitive).
/// Equal values order the int first.
func compareIntToFloat(_ i: Int64, _ f: Double) -> Int {
    if f.isNaN { return -1 }
    // 2^63 is the first Double above Int64.max; -2^63 is Int64.min exactly.
    if f >= 9_223_372_036_854_775_808.0 { return -1 }
    if f < -9_223_372_036_854_775_808.0 { return 1 }
    let whole = f.rounded(.towardZero)
    // In range by the two guards above: -2^63 <= whole < 2^63.
    let wholeInt = Int64(whole)
    if i != wholeInt { return i < wholeInt ? -1 : 1 }
    if f > whole { return -1 }
    if f < whole { return 1 }
    return -1
}
