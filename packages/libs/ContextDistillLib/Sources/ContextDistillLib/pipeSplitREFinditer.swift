// Hand-written scanner for PIPE_SPLIT_RE; no regex engine.

import Foundation

// MARK: - PIPE_SPLIT_RE
// Pattern: \s+\|\s+
// No anchors, no groups.  Finds all runs of whitespace-|-whitespace.

/// finditer for PIPE_SPLIT_RE.
public func pipeSplitREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        guard isPythonWhitespace(scalars[i]) else { i += 1; continue }
        let start = i
        while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
        guard i < n && scalars[i].value == 0x7C else { continue } // |
        i += 1
        guard i < n && isPythonWhitespace(scalars[i]) else { continue }
        while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
        results.append(MatchResult(start: start, end: i, groups: []))
    }
    return results
}
