// Hand-written scanner for LIST_MARKER_RE; no regex engine.

import Foundation

// MARK: - LIST_MARKER_RE
// Pattern: ^\s*(?:[-*+•]|\d+[.)])\s+
// Anchored at ^. No MULTILINE. Returns 0 or 1 match on the full text.

/// finditer for LIST_MARKER_RE.
public func listMarkerREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    guard i < n else { return [] }
    let v = scalars[i].value
    // Unordered bullet: - * + or • (U+2022).
    if v == 0x2D || v == 0x2A || v == 0x2B || v == 0x2022 {
        i += 1
        // Expect \s+.
        guard i < n && isPythonWhitespace(scalars[i]) else { return [] }
        while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
        return [MatchResult(start: 0, end: i, groups: [])]
    }
    // The numbered marker's \d is Unicode decimal (Nd), not an ASCII class.
    if pyIsDigit(scalars[i]) {
        while i < n && pyIsDigit(scalars[i]) { i += 1 }
        guard i < n && (scalars[i].value == 0x2E || scalars[i].value == 0x29)
        else { return [] }
        i += 1
        guard i < n && isPythonWhitespace(scalars[i]) else { return [] }
        while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
        return [MatchResult(start: 0, end: i, groups: [])]
    }
    return []
}
