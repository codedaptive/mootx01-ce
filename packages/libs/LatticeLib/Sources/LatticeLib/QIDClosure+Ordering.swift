// QIDClosure+Ordering.swift
//
// Numeric Q-ID ordering for the closure (QIDClosure.swift).

import Foundation

extension QIDClosure {
    /// Numeric ordering by the integer part of the Q-ID ("Q146" < "Q1084" <
    /// "Q25265"). Q-IDs are "Q" followed by digits; the integer parse is the
    /// canonical sort the pinned artifact uses. A Q-ID
    /// whose digits do not parse sorts as `0` (defensive; the pinned artifact
    /// never contains such a value).
    static func qidLess(_ a: String, _ b: String) -> Bool {
        let na = qidInt(a)
        let nb = qidInt(b)
        if na != nb { return na < nb }
        // Stable tie-break on the raw string (parse-failure collisions only).
        return a < b
    }

    /// The integer part of a Q-ID ("Q146" → 146). Returns 0 when the value has
    /// no parseable trailing integer (defensive; not present in the artifact)
    /// or when the string is empty — 0 is the null Q-ID at the SubstrateML
    /// lattice-anchor boundary.
    public static func qidInt(_ qid: String) -> UInt64 {
        let digits = qid.drop(while: { !$0.isNumber })
        return UInt64(digits) ?? 0
    }
}
