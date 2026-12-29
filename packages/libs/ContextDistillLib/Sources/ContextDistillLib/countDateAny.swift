// Shape-classifier scanner (record_shape_classifier.py): DATE_ANY.

import Foundation

// MARK: - countDateAny
// Python:
//   DATE_ANY = re.compile(
//       r"\b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?"
//       r"|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b"
//   )
//   date_mentions = len(DATE_ANY.findall(content))
//
// Alternation order: ISO date (longest) → short date → 4-digit year (shortest).
// Python's regex engine uses the first alternative that succeeds (with backtracking
// within each alternative).  This scanner follows the same order.

/// Counts all non-overlapping DATE_ANY matches in `content`.
///
/// Mirrors `len(DATE_ANY.findall(content))` in record_shape_classifier.py.
func countDateAny(_ content: String) -> Int {
    let v = content.unicodeScalars
    var count = 0
    var i = v.startIndex

    while i < v.endIndex {
        // \b requires the position to be a word-boundary start and the current
        // char to be a digit (all three date alternatives start with \d).
        guard isDigit(v[i]) && isWBStart(v, at: i) else {
            i = v.index(after: i)
            continue
        }

        if let end = tryISODateBacktrack(v, from: i) {
            count += 1
            i = end
            continue
        }

        if let end = tryShortDate(v, from: i), isWBEnd(v, at: end) {
            count += 1
            i = end
            continue
        }

        if let end = tryDigits(v, from: i, count: 4), isWBEnd(v, at: end) {
            count += 1
            i = end
            continue
        }

        i = v.index(after: i)
    }
    return count
}
