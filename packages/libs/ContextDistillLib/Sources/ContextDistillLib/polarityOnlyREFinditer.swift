// Hand-written scanner for POLARITY_ONLY_RE; no regex engine.

import Foundation

// MARK: - POLARITY_ONLY_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:yes|no)\b[.!?\s]*$
// Anchored at ^ and $.  Returns 0 or 1 match.

/// finditer for POLARITY_ONLY_RE.
public func polarityOnlyREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    guard matchWordCI(scalars, at: &i, "yes") || matchWordCI(scalars, at: &i, "no")
    else { return [] }
    guard pyWordBoundary(at: i, in: scalars) else { return [] }
    while i < n {
        let v = scalars[i].value
        if isPythonWhitespace(scalars[i]) || v == 0x2E || v == 0x21 || v == 0x3F {
            i += 1
        } else { break }
    }
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
