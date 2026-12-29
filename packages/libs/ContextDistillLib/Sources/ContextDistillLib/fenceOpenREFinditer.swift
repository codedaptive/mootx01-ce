// Hand-written scanner for FENCE_OPEN_RE; no regex engine.

import Foundation

// MARK: - FENCE_OPEN_RE
// Pattern: ^\s*(`{3,}|~{3,})
// Anchored at ^.  Returns 0 or 1 match.

/// finditer for FENCE_OPEN_RE.
public func fenceOpenREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    guard i < n else { return [] }
    let v = scalars[i].value
    guard v == 0x60 /* ` */ || v == 0x7E /* ~ */ else { return [] }
    let start = i
    let fence = v
    while i < n && scalars[i].value == fence { i += 1 }
    guard i - start >= 3 else { return [] }
    let groupText = scalars[start ..< i].asString()
    return [MatchResult(start: 0, end: i, groups: [groupText])]
}
