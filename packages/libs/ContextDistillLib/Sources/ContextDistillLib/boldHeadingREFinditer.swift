// Hand-written scanner for BOLD_HEADING_RE; no regex engine.

import Foundation

// MARK: - BOLD_HEADING_RE
// Pattern: ^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$
// Anchored at ^ and $.  Returns 0 or 1 match.

/// finditer for BOLD_HEADING_RE.
public func boldHeadingREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    guard i + 1 < n && scalars[i].value == 0x2A && scalars[i + 1].value == 0x2A
    else { return [] }
    i += 2
    let contentStart = i
    var count = 0
    while i < n && scalars[i].value != 0x2A && scalars[i].value != 0x0A && count < 120 {
        i += 1; count += 1
    }
    guard count >= 1 else { return [] }
    guard i + 1 < n && scalars[i].value == 0x2A && scalars[i + 1].value == 0x2A
          && contentStart < i  // at least 1 content char
    else { return [] }
    i += 2
    // \s*  (but no \n — $ without MULTILINE means end of string or before \n)
    while i < n && (scalars[i].value == 0x20 || scalars[i].value == 0x09) { i += 1 }
    if i < n && scalars[i].value == 0x3A { i += 1 }
    while i < n && (scalars[i].value == 0x20 || scalars[i].value == 0x09) { i += 1 }
    // $ — end of string (no MULTILINE).
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
