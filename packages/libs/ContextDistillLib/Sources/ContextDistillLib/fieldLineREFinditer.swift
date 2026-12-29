// Hand-written scanner for FIELD_LINE_RE; no regex engine.

import Foundation

// MARK: - FIELD_LINE_RE
// Pattern: ^\s*[A-Za-z][A-Za-z0-9 _./()-]{0,80}:\s*\S
// Anchored at ^.  Returns 0 or 1 match.

/// finditer for FIELD_LINE_RE.
public func fieldLineREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    guard i < n && isASCIIAlpha(scalars[i].value) else { return [] }
    i += 1
    var count = 0
    while i < n && count < 80 {
        let v = scalars[i].value
        if isASCIIAlnum(v) || v == 0x20 || v == 0x5F || v == 0x2E || v == 0x2F
           || v == 0x28 || v == 0x29 || v == 0x2D {
            i += 1; count += 1
        } else { break }
    }
    guard i < n && scalars[i].value == 0x3A else { return [] }
    i += 1
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    // \S — at least one non-whitespace.
    guard i < n && !isPythonWhitespace(scalars[i]) else { return [] }
    return [MatchResult(start: 0, end: i + 1, groups: [])]
}
