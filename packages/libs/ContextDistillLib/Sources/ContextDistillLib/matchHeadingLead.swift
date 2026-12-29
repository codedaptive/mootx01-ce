// Shape-classifier scanner (record_shape_classifier.py): HEADING_LEAD.

import Foundation

// MARK: - HEADING_LEAD scanner
// Python:
//   HEADING_LEAD = re.compile(
//       r"^\s*(?:chapter|section|part|act|scene|title|book summary)\b",
//       re.IGNORECASE,
//   )
//
// Keywords use Python re.IGNORECASE scalar comparisons.
// The following \b requires the next scalar to be a non-word scalar or absent.

/// The seven heading keywords. This is not the oracle's order (chapter, section,
/// part, act, scene, title, book summary). No keyword is a prefix of another, so
/// at most one can match at the start of a line and the order does not change the
/// result.
private let headingKeywords: [String] = [
    "book summary", "chapter", "section", "part", "act", "scene", "title",
]

/// Returns true when `line` starts with optional whitespace followed by a heading
/// keyword (case-insensitive) at a word boundary.
///
/// Mirrors `bool(HEADING_LEAD.match(line))` in record_shape_classifier.py.
/// Uses Python re.IGNORECASE scalar equivalence, including ſ/s and İ/i,
/// without expanding a scalar into multiple keyword letters.
func matchHeadingLead(_ line: String) -> Bool {
    let v = line.unicodeScalars
    var i = v.startIndex
    while i < v.endIndex && isPythonWhitespace(v[i]) { i = v.index(after: i) }
    guard i < v.endIndex else { return false }

    let remaining = Array(v[i...])
    for keyword in headingKeywords {
        let expected = Array(keyword.unicodeScalars)
        guard remaining.count >= expected.count,
              zip(remaining, expected).allSatisfy({ pyIgnoreCaseEqual($0.0, $0.1) }) else { continue }
        if expected.count == remaining.count || !isWordChar(remaining[expected.count]) {
            return true
        }
    }
    return false
}
