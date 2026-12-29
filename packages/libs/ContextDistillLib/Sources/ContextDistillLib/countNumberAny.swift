// Shape-classifier scanner (record_shape_classifier.py): NUMBER_ANY.

import Foundation

// MARK: - countNumberAny
// Python:
//   NUMBER_ANY = re.compile(r"\b\d+(?:[.,]\d+)?\b")
//   number_mentions = len(NUMBER_ANY.findall(content))

/// Counts all non-overlapping NUMBER_ANY matches in `content`.
///
/// Mirrors `len(NUMBER_ANY.findall(content))` in record_shape_classifier.py.
///
/// Python's regex engine backtracks over the optional `(?:[.,]\d+)?` group when the
/// trailing `\b` would otherwise fail.  For example, "1,234a" matches "1" (not
/// "1,234") because consuming the optional group leaves "4a" with no word boundary,
/// but the mandatory-only match "1" has a boundary before ",".  This function
/// replicates that backtracking by checking `isWBEnd` at the mandatory-only position
/// whenever the extended (with optional) position fails.
func countNumberAny(_ content: String) -> Int {
    let v = content.unicodeScalars
    var count = 0
    var i = v.startIndex

    while i < v.endIndex {
        guard isDigit(v[i]) && isWBStart(v, at: i) else {
            i = v.index(after: i)
            continue
        }

        // \d+: consume one or more digits — record end of mandatory portion.
        var afterMandatory = i
        while afterMandatory < v.endIndex && isDigit(v[afterMandatory]) {
            afterMandatory = v.index(after: afterMandatory)
        }

        // Python's greedy engine tries the optional first; if trailing \b fails it
        // backtracks and tries the mandatory-only match.
        var matched = false
        if afterMandatory < v.endIndex &&
           (v[afterMandatory].value == 0x2E /* . */ || v[afterMandatory].value == 0x2C /* , */) {
            let afterSep = v.index(after: afterMandatory)
            if afterSep < v.endIndex && isDigit(v[afterSep]) {
                var afterOptional = afterSep
                while afterOptional < v.endIndex && isDigit(v[afterOptional]) {
                    afterOptional = v.index(after: afterOptional)
                }
                if isWBEnd(v, at: afterOptional) {
                    count += 1
                    i = afterOptional
                    matched = true
                }
                // This is the Python backtrack: optional consumed but \b failed → try without.
            }
        }

        if !matched {
            if isWBEnd(v, at: afterMandatory) {
                count += 1
                i = afterMandatory
            } else {
                // Neither form satisfies the trailing boundary (e.g. "01T").
                i = v.index(after: i)
            }
        }
    }
    return count
}
