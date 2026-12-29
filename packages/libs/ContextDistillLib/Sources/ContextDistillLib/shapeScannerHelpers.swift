// Shape-classifier scanner (record_shape_classifier.py): scalar predicates, word boundaries and the digit and date sub-scanners shared by several scanners.

import Foundation

// MARK: - Scalar-level predicates

/// True for Unicode decimal digits (Nd), matching Python regex `\d`.
@inline(__always)
func isDigit(_ s: Unicode.Scalar) -> Bool {
    pyIsDigit(s)
}

/// Python Unicode `\w`, used for the shape patterns' word-boundary checks.
@inline(__always)
func isWordChar(_ s: Unicode.Scalar) -> Bool {
    isPythonWordChar(s)
}

/// True when `i` is a word-boundary START: the position before `i` is non-word
/// (or `i` is the beginning of the view).
///
/// Mirrors Python `\b` at the leftmost boundary of a pattern match.
@inline(__always)
func isWBStart(_ v: String.UnicodeScalarView, at i: String.UnicodeScalarView.Index) -> Bool {
    i == v.startIndex || !isWordChar(v[v.index(before: i)])
}

/// True when `i` is a word-boundary END: the scalar at `i` is non-word
/// (or `i` is past the end of the view).
///
/// Mirrors Python `\b` at the rightmost boundary of a pattern match.
@inline(__always)
func isWBEnd(_ v: String.UnicodeScalarView, at i: String.UnicodeScalarView.Index) -> Bool {
    i >= v.endIndex || !isWordChar(v[i])
}

// MARK: - Fixed-count digit scanner

/// Advances from `i` by exactly `count` Unicode decimal digit scalars.
/// Returns the index immediately after the last digit, or nil if
/// fewer than `count` consecutive digits are present.
func tryDigits(
    _ v: String.UnicodeScalarView,
    from i: String.UnicodeScalarView.Index,
    count: Int
) -> String.UnicodeScalarView.Index? {
    var j = i
    for _ in 0..<count {
        guard j < v.endIndex && isDigit(v[j]) else { return nil }
        j = v.index(after: j)
    }
    return j
}

// MARK: - DATE_ANY scanner (for countDateAny)
// Python:
//   DATE_ANY = re.compile(
//       r"\b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?"
//       r"|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b"
//   )
//
// Three alternatives in order: ISO date, short date, 4-digit year.
// Python alternation: the first alternative that succeeds (including after
// backtracking within it) is used.  This scanner follows the same order.

/// Attempts ISO date pattern \d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?
/// with backtracking: tries longest match first (date+T+hh:mm:ss), then shorter
/// forms, returning the first end index that satisfies the trailing \b.
/// Returns nil when no version satisfies the boundary.
///
/// Used by both `matchDateLead` and `countDateAny`.
func tryISODateBacktrack(
    _ v: String.UnicodeScalarView,
    from i: String.UnicodeScalarView.Index
) -> String.UnicodeScalarView.Index? {
    guard let y4 = tryDigits(v, from: i, count: 4) else { return nil }
    guard y4 < v.endIndex && v[y4].value == 0x2D else { return nil }
    let a1 = v.index(after: y4)
    guard let m2 = tryDigits(v, from: a1, count: 2) else { return nil }
    guard m2 < v.endIndex && v[m2].value == 0x2D else { return nil }
    let a2 = v.index(after: m2)
    guard let d2 = tryDigits(v, from: a2, count: 2) else { return nil }

    // Collect candidate end positions from longest to shortest
    var candidates: [String.UnicodeScalarView.Index] = []

    if d2 < v.endIndex && v[d2].value == 0x54 /* T */ {
        let aT = v.index(after: d2)
        if let h2 = tryDigits(v, from: aT, count: 2),
           h2 < v.endIndex && v[h2].value == 0x3A /* : */,
           let mn2 = tryDigits(v, from: v.index(after: h2), count: 2) {
            if mn2 < v.endIndex && v[mn2].value == 0x3A,
               let sc2 = tryDigits(v, from: v.index(after: mn2), count: 2) {
                candidates.append(sc2)  // date+Thh:mm:ss
            }
            candidates.append(mn2)  // date+Thh:mm
        }
        // If T-parsing fails, fall through to date-only below
    }
    candidates.append(d2)  // date-only

    for end in candidates where isWBEnd(v, at: end) {
        return end
    }
    return nil
}

/// Attempts short-date pattern \d{1,2}[/-]\d{1,2}[/-]\d{2,4}.
/// Returns the end index, or nil when the pattern does not match.
func tryShortDate(
    _ v: String.UnicodeScalarView,
    from i: String.UnicodeScalarView.Index
) -> String.UnicodeScalarView.Index? {
    var j = i
    guard j < v.endIndex && isDigit(v[j]) else { return nil }
    j = v.index(after: j)
    if j < v.endIndex && isDigit(v[j]) { j = v.index(after: j) }
    guard j < v.endIndex && (v[j].value == 0x2F || v[j].value == 0x2D) else { return nil }
    j = v.index(after: j)
    guard j < v.endIndex && isDigit(v[j]) else { return nil }
    j = v.index(after: j)
    if j < v.endIndex && isDigit(v[j]) { j = v.index(after: j) }
    guard j < v.endIndex && (v[j].value == 0x2F || v[j].value == 0x2D) else { return nil }
    j = v.index(after: j)
    var digitCount = 0
    while j < v.endIndex && isDigit(v[j]) && digitCount < 4 {
        j = v.index(after: j)
        digitCount += 1
    }
    guard digitCount >= 2 else { return nil }
    return j
}
