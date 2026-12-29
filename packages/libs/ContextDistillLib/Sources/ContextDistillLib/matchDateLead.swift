// Shape-classifier scanner (record_shape_classifier.py): DATE_LEAD.

import Foundation

// MARK: - DATE_LEAD scanner
// Python:
//   DATE_LEAD = re.compile(
//       r"^\s*(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?"
//       r"|\d{1,2}[/-]\d{1,2}[/-]\d{2,4})\b"
//   )
//
// The optional T-time suffix `(?:T\d{2}:\d{2}(?::\d{2})?)?` is tried greedily.
// Python's backtracking engine rolls back the optional parts when the trailing \b
// would otherwise fail.  The scanner replicates this by trying from longest
// (date+Thh:mm:ss) to shortest (date-only) and accepting the first form that
// satisfies the boundary.

/// Returns true when `line` starts with optional whitespace followed by a date
/// in ISO (YYYY-MM-DD[Thh:mm[:ss]]) or short (M-D-YY etc.) form at a word boundary.
///
/// Mirrors `bool(DATE_LEAD.match(line))` in record_shape_classifier.py.
func matchDateLead(_ line: String) -> Bool {
    let v = line.unicodeScalars
    var i = v.startIndex
    while i < v.endIndex && isPythonWhitespace(v[i]) { i = v.index(after: i) }
    guard i < v.endIndex && isDigit(v[i]) else { return false }

    if let end = tryISODateBacktrack(v, from: i), isWBEnd(v, at: end) { return true }

    if let end = tryShortDate(v, from: i), isWBEnd(v, at: end) { return true }

    return false
}
