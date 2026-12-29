// UDCTreeDistance.swift
//
// Part of lattice distance; the overview is in LatticeDistance.swift.

import Foundation
import SubstrateTypes

// MARK: - UDC tree distance

public enum UDCTreeDistance {

    /// Returns the longest common prefix length (in characters).
    @inlinable
    public static func longestCommonPrefixLength(_ a: String, _ b: String) -> Int {
        let aChars = Array(a)
        let bChars = Array(b)
        let n = min(aChars.count, bChars.count)
        var i = 0
        while i < n && aChars[i] == bChars[i] { i += 1 }
        return i
    }

    /// UDC tree distance per glref oracle (cookbook § 8.3).
    ///
    /// Formula: raw = (lenA - lcp) + (lenB - lcp), divisor = max(lenA, lenB).
    /// Guard: both-empty strings are equal (caught by the identity check);
    /// when maxLen = 0, return 0.0.
    ///
    /// The raw metric's codomain is [0, 2] (e.g. two non-empty strings with
    /// no common prefix and equal length yield raw = 2 * len / len = 2.0).
    /// CompositeDistance requires a normalized [0, 1] component and asserts
    /// this invariant via precondition. Clamp before returning to satisfy
    /// that invariant at the source.
    public static func distance(_ a: String, _ b: String) -> Double {
        if a == b { return 0.0 }
        let lenA = a.count
        let lenB = b.count
        let maxLen = max(lenA, lenB)
        // Guard: both-empty are equal and caught above; a non-empty vs
        // empty pair yields maxLen > 0. Explicit guard to match glref.
        if maxLen == 0 { return 0.0 }
        let lcp = longestCommonPrefixLength(a, b)
        let raw = Double((lenA - lcp) + (lenB - lcp))
        // Clamp to [0, 1] — the raw metric's codomain is [0, 2] but
        // CompositeDistance.distance(latticeDistance:...) requires [0, 1].
        return min(1.0, max(0.0, raw / Double(maxLen)))
    }
}
