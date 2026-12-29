// Hand-written scanner for NUMBER_RE; no regex engine.

import Foundation

// MARK: - NUMBER_RE
// Pattern: \b\d+(?:[.,]\d+)?\b
// Word boundary before and after.  Python decimal digits (Nd).  [.,] = literal . or ,.

/// finditer for NUMBER_RE.
public func numberREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        // Must be a Python regex digit at a word boundary.  Both the start and the end
        // use pyWordBoundary (Python \b over Unicode word characters), so a word
        // character right after the number, as in "183m", blocks the match.
        guard pyIsDigit(scalars[i])
              && pyWordBoundary(at: i, in: scalars)
        else { i += 1; continue }
        let start = i
        while i < n && pyIsDigit(scalars[i]) { i += 1 }
        let afterDigits = i  // position after the mandatory \d+ part

        // Optional decimal part: [.,] followed by one or more digits.
        // Greedy: try with decimal first; backtrack to afterDigits if \b fails.
        if i < n && (scalars[i].value == 0x2E || scalars[i].value == 0x2C)
           && i + 1 < n && pyIsDigit(scalars[i + 1])
        {
            i += 1  // consume . or ,
            while i < n && pyIsDigit(scalars[i]) { i += 1 }
            // Check word boundary after the full number including decimal.
            if !pyWordBoundary(at: i, in: scalars) {
                // Decimal part consumed but \b fails — backtrack to integer-only match.
                i = afterDigits
            }
        }

        // Re-check boundary at the current end position (after possible backtrack).
        guard pyWordBoundary(at: i, in: scalars) else { i = afterDigits; continue }
        results.append(MatchResult(start: start, end: i, groups: []))
    }
    return results
}
