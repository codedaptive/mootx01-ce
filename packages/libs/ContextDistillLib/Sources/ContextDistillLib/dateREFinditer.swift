// Hand-written scanner for DATE_RE; no regex engine.

import Foundation

// MARK: - DATE_RE
// Pattern: \b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b
// Three alternatives tried left-to-right.  Word boundaries at start/end.
// No capturing groups.

/// Attempts to match alt-1 of DATE_RE at `i`: `\d{4}-\d{2}-\d{2}(...)?`.
/// Returns end position or nil.
private func matchDateAlt1(_ s: [Unicode.Scalar], at i: Int) -> Int? {
    let n = s.count
    guard i + 10 <= n else { return nil }
    guard (0..<4).allSatisfy({ pyIsDigit(s[i + $0]) }) else { return nil }
    guard s[i + 4].value == 0x2D else { return nil }  // -
    guard pyIsDigit(s[i + 5]) && pyIsDigit(s[i + 6]) else { return nil }
    guard s[i + 7].value == 0x2D else { return nil }  // -
    guard pyIsDigit(s[i + 8]) && pyIsDigit(s[i + 9]) else { return nil }
    var end = i + 10
    if end < n && s[end].value == 0x54 /* T */ {
        guard end + 6 <= n else { return end }
        guard pyIsDigit(s[end + 1]) && pyIsDigit(s[end + 2]) else { return end }
        guard s[end + 3].value == 0x3A else { return end }  // :
        guard pyIsDigit(s[end + 4]) && pyIsDigit(s[end + 5]) else { return end }
        end += 6
        if end < n && s[end].value == 0x3A && end + 3 <= n
           && pyIsDigit(s[end + 1]) && pyIsDigit(s[end + 2])
        {
            end += 3
        }
    }
    return end
}

/// Attempts to match alt-2 of DATE_RE at `i`: `\d{1,2}[/-]\d{1,2}[/-]\d{2,4}`.
/// Returns end position or nil.
private func matchDateAlt2(_ s: [Unicode.Scalar], at i: Int) -> Int? {
    let n = s.count
    guard i < n && pyIsDigit(s[i]) else { return nil }
    var j = i + 1
    if j < n && pyIsDigit(s[j]) { j += 1 }  // second digit (optional)
    guard j < n && (s[j].value == 0x2F || s[j].value == 0x2D) else { return nil } // / or -
    j += 1
    guard j < n && pyIsDigit(s[j]) else { return nil }
    j += 1
    if j < n && pyIsDigit(s[j]) { j += 1 }  // second digit (optional)
    guard j < n && (s[j].value == 0x2F || s[j].value == 0x2D) else { return nil }
    j += 1
    guard j < n && pyIsDigit(s[j]) else { return nil }
    j += 1
    guard j < n && pyIsDigit(s[j]) else { return nil }
    j += 1
    if j < n && pyIsDigit(s[j]) {
        j += 1
        if j < n && pyIsDigit(s[j]) { j += 1 }
    }
    return j
}

/// finditer for DATE_RE.
public func dateREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        // Must be a digit at a word boundary.
        guard pyIsDigit(scalars[i])
              && pyWordBoundary(at: i, in: scalars)
        else { i += 1; continue }
        // Try alt-1 first (longest, YYYY-MM-DD...).
        if let end = matchDateAlt1(scalars, at: i), pyWordBoundary(at: end, in: scalars) {
            results.append(MatchResult(start: i, end: end, groups: []))
            i = end
            continue
        }
        // Try alt-2 (M/D/YY or M-D-YYYY).
        if let end = matchDateAlt2(scalars, at: i), pyWordBoundary(at: end, in: scalars) {
            results.append(MatchResult(start: i, end: end, groups: []))
            i = end
            continue
        }
        // Try alt-3: exactly 4 digits with word boundary at end.
        let j4 = i + 4
        if j4 <= n && (0..<4).allSatisfy({ pyIsDigit(scalars[i + $0]) })
           && pyWordBoundary(at: j4, in: scalars)
        {
            results.append(MatchResult(start: i, end: j4, groups: []))
            i = j4
            continue
        }
        i += 1
    }
    return results
}
