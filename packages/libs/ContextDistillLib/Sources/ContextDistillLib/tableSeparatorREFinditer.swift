// Hand-written scanner for TABLE_SEPARATOR_RE; no regex engine.

import Foundation

// MARK: - TABLE_SEPARATOR_RE
// Pattern: ^\s*\|?\s*:?-{3,}:?\s*(?:\|\s*:?-{3,}:?\s*)+\|?\s*$
// Anchored at ^ and $.  Returns 0 or 1 match.

/// Matches one cell `\s*:?-{3,}:?\s*` starting at `i`. On success it advances `i`
/// past the cell and returns true. With fewer than three dashes it returns false
/// and leaves `i` unchanged, so the caller can back out a pipe that is not
/// followed by a valid cell.
private func matchTableCell(_ s: [Unicode.Scalar], at i: inout Int) -> Bool {
    let n = s.count
    var k = i
    while k < n && isPythonWhitespace(s[k]) { k += 1 }
    // :?
    if k < n && s[k].value == 0x3A { k += 1 }
    let dashStart = k
    while k < n && s[k].value == 0x2D { k += 1 }
    guard k - dashStart >= 3 else { return false }
    if k < n && s[k].value == 0x3A { k += 1 }
    while k < n && isPythonWhitespace(s[k]) { k += 1 }
    i = k
    return true
}

/// finditer for TABLE_SEPARATOR_RE.
public func tableSeparatorREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    if i < n && scalars[i].value == 0x7C { i += 1 }
    // First cell: \s*:?-{3,}:?\s*
    guard matchTableCell(scalars, at: &i) else { return [] }
    // (?:\|\s*:?-{3,}:?\s*)+ — at least ONE pipe+cell. A pipe whose cell does not
    // match is not consumed: the group ends before it, and the trailing `\|?`
    // below takes it.
    guard i < n && scalars[i].value == 0x7C else { return [] }
    var cellCount = 0
    while i < n && scalars[i].value == 0x7C {
        let pipeAt = i
        i += 1  // consume |
        guard matchTableCell(scalars, at: &i) else { i = pipeAt; break }
        cellCount += 1
    }
    guard cellCount >= 1 else { return [] }
    if i < n && scalars[i].value == 0x7C { i += 1 }
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    // $
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
