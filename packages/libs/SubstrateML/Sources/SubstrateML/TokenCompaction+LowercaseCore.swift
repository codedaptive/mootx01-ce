// TokenCompaction+LowercaseCore.swift
//
// Word-core extraction of `TokenCompaction` (TokenCompaction.swift).

import Foundation

extension TokenCompaction {
    /// The token's word core: leading/trailing ASCII punctuation stripped,
    /// ASCII letters lowercased (ASCII-only fold — no locale). Internal
    /// apostrophes/hyphens stay, so "doesn't" cores to "doesn't" and never
    /// matches a drop table (negation survival, rule 1).
    static func lowercaseCore(of token: String) -> String {
        let scalars = Array(token.unicodeScalars)
        var start = 0
        var end = scalars.count
        while start < end, isStrippablePunct(scalars[start]) { start += 1 }
        while end > start, isStrippablePunct(scalars[end - 1]) { end -= 1 }
        var out = String.UnicodeScalarView()
        for s in scalars[start..<end] {
            if s.value >= 65 && s.value <= 90 { // A-Z → a-z
                out.append(Unicode.Scalar(s.value + 32)!)
            } else {
                out.append(s)
            }
        }
        return String(out)
    }

    /// ASCII punctuation strippable at token edges for core extraction.
    private static func isStrippablePunct(_ s: Unicode.Scalar) -> Bool {
        switch s {
        case ".", ",", ";", ":", "!", "?", "\"", "'", "(", ")", "[", "]",
             "{", "}", "-", "*", "_", "`":
            return true
        default:
            return false
        }
    }
}
