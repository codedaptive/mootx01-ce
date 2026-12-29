// Hand-written scanner for MARKDOWN_HEADING_RE; no regex engine.

import Foundation

// MARK: - MARKDOWN_HEADING_RE
// Pattern: ^(?P<marks>#{1,6})\s+\S
// Anchored at ^.  Group 0 ("marks") = the # signs.  Returns 0 or 1 match.

/// finditer for MARKDOWN_HEADING_RE.
public func markdownHeadingREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    guard n > 0 && scalars[0].value == 0x23 /* # */ else { return [] }
    var i = 0
    while i < n && scalars[i].value == 0x23 && i < 6 { i += 1 }
    let markCount = i
    guard markCount >= 1 else { return [] }
    guard i < n && isPythonWhitespace(scalars[i]) else { return [] }
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    // \S — one non-whitespace char must follow.
    guard i < n && !isPythonWhitespace(scalars[i]) else { return [] }
    let marksText = String(String.UnicodeScalarView(scalars[0 ..< markCount]))
    // End of match is at i+1 (includes the \S char).
    return [MatchResult(start: 0, end: i + 1, groups: [marksText])]
}
