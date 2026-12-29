// Hand-written scanner for INLINE_NUMBERED_RE; no regex engine.

import Foundation

// MARK: - INLINE_NUMBERED_RE
// Pattern: (?:^|\s)(?P<marker>\d+[.)]\s+)
//
// The non-capturing group (?:^|\s) consumes the preceding whitespace or is
// zero-width at position 0.  The captured group "marker" = digits + separator
// + trailing whitespace.
//
// Python finditer returns matches that include the \s before the marker.
// Group 1 (index 0) is the "marker" group.

/// finditer for INLINE_NUMBERED_RE.
public func inlineNumberedREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        // Python `(?:^|\s)` at position i. The `^` branch is zero-width and only
        // matches at position 0, so it is tried first there and needs a digit at 0.
        // Otherwise the `\s` branch consumes the whitespace scalar at i, and the
        // marker digits start after it. At position 0 with leading whitespace
        // (" 1. foo") the `^` branch fails and the `\s` branch matches.
        let matchStart = i
        var j: Int
        if i == 0 && pyIsDigit(scalars[0]) {
            j = 0
        } else if isPythonWhitespace(scalars[i]) {
            j = i + 1
        } else {
            i += 1; continue
        }
        guard j < n && pyIsDigit(scalars[j]) else { i += 1; continue }
        let markerStart = j
        while j < n && pyIsDigit(scalars[j]) { j += 1 }
        guard j < n && (scalars[j].value == 0x2E || scalars[j].value == 0x29)
        else { i += 1; continue }
        j += 1
        // Expect \s+.
        guard j < n && isPythonWhitespace(scalars[j]) else { i += 1; continue }
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        // Group "marker" = markerStart..j (digits + sep + whitespace).
        let markerText = scalars[markerStart ..< j].asString()
        results.append(MatchResult(
            start: matchStart,
            end: j,
            groups: [markerText]
        ))
        // Advance past the consumed whitespace anchor (not re-use).
        i = j
    }
    return results
}
