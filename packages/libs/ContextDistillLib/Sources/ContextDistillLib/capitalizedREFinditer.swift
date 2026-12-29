// Hand-written scanner for CAPITALIZED_RE; no regex engine.

import Foundation

// MARK: - CAPITALIZED_RE
// Pattern: \b[A-Z][A-Za-z0-9_-]+\b
// Word boundary, uppercase letter, then one or more alnum/underscore/hyphen.
// The + means at least ONE more char after the leading uppercase, so minimum 2.

/// finditer for CAPITALIZED_RE.
public func capitalizedREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        // CAPITALIZED_RE: \b[A-Z][A-Za-z0-9_-]+\b
        //
        // Python \b uses FULL Unicode \w semantics, not ASCII-only.  A Unicode
        // letter like 'ñ' is \w in Python, so "Española" has no \b between 'E'
        // and 's' (both Unicode word chars) or between 's' and 'ñ'.  We must use
        // pyWordBoundary (which calls isPythonWordChar) to avoid false positives
        // inside Unicode words.
        //
        // The character class [A-Z] is ASCII-only; [A-Za-z0-9_-] is ASCII-only.
        // So the START must be an ASCII uppercase letter at a Python word boundary.
        guard isASCIIUpper(scalars[i].value) && pyWordBoundary(at: i, in: scalars)
        else { i += 1; continue }
        let start = i
        i += 1
        // One or more [A-Za-z0-9_-].
        guard i < n else { continue }
        let afterFirst = i  // position to reset to on failure
        let sv = scalars[i].value
        guard isASCIIAlnum(sv) || sv == 0x5F || sv == 0x2D else {
            // Only a single uppercase letter — no second char; skip.
            continue
        }
        i += 1
        while i < n {
            let v = scalars[i].value
            if isASCIIAlnum(v) || v == 0x5F || v == 0x2D { i += 1 } else { break }
        }
        // Trailing hyphens break the trailing \b because `-` is not \w in Python.
        // Back up over them to find the actual end position where \b can fire.
        // Note: `_` (0x5F) IS a Python word char, `-` (0x2D) is NOT.
        while i > afterFirst && scalars[i - 1].value == 0x2D { i -= 1 }
        // Confirm the match ends at a Python word boundary and has at least 2 chars.
        guard i > start + 1 && pyWordBoundary(at: i, in: scalars) else {
            i = afterFirst  // skip past the uppercase letter and retry
            continue
        }
        results.append(MatchResult(start: start, end: i, groups: []))
    }
    return results
}
