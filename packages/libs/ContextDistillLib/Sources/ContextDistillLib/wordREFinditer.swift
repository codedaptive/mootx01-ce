// Hand-written scanner for WORD_RE; no regex engine.

import Foundation

// MARK: - WORD_RE
// Pattern: [A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*
// No anchors, no groups.  ASCII-only.

/// finditer for WORD_RE.
public func wordREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        guard isASCIIAlnum(scalars[i].value) else { i += 1; continue }
        let start = i
        while i < n && isASCIIAlnum(scalars[i].value) { i += 1 }
        // Optional extension: ['-][A-Za-z0-9]+  (can repeat)
        while i < n {
            let sep = scalars[i].value
            // ['-] in Python: the - at end of character class is literal.
            // So it matches ' (0x27) or - (0x2D).
            guard (sep == 0x27 || sep == 0x2D) else { break }
            guard i + 1 < n && isASCIIAlnum(scalars[i + 1].value) else { break }
            i += 1  // consume ' or -
            while i < n && isASCIIAlnum(scalars[i].value) { i += 1 }
        }
        results.append(MatchResult(start: start, end: i, groups: []))
    }
    return results
}
