// Shape-classifier scanner (record_shape_classifier.py): EMAIL.

import Foundation

// MARK: - countEmail
// Python:
//   EMAIL = re.compile(r"\b[^\s@]+@[^\s@]+\.[^\s@]+\b")
//   email_mentions = len(EMAIL.findall(content))
//
// The trailing \b requires the last matched character to be \w and the
// following character to be \W (or end of string).
//
// Python's backtracking within the final [^\s@]+ is emulated: we greedily
// consume all domain characters, then trim trailing non-word characters until
// a valid word boundary is found.  This matches "user@example.com" even when
// followed by a period or closing parenthesis.

/// True for [^\s@]: any scalar that is not Python whitespace (`isPythonWhitespace`) and not '@'.
@inline(__always)
private func isEmailChar(_ s: Unicode.Scalar) -> Bool {
    !isPythonWhitespace(s) && s.value != 0x40 /* @ */
}

/// Counts all non-overlapping EMAIL matches in `content`.
///
/// Mirrors `len(EMAIL.findall(content))` in record_shape_classifier.py.
func countEmail(_ content: String) -> Int {
    let v = content.unicodeScalars
    var count = 0
    var i = v.startIndex

    while i < v.endIndex {
        // \b requires a word-boundary start.  Since [^\s@] can include non-word
        // chars, the pattern's leading \b means the char at `i` must be a \w
        // (because the position is \W→\w).  Non-word-char leads cannot start
        // an email under this constraint.
        guard isWordChar(v[i]) && isWBStart(v, at: i) else {
            i = v.index(after: i)
            continue
        }

        if let end = tryEmail(v, from: i) {
            count += 1
            i = end
        } else {
            i = v.index(after: i)
        }
    }
    return count
}

/// Attempts to match the EMAIL pattern starting at `i`.
/// Returns the end index of the match (satisfying trailing \b), or nil.
///
/// The function finds the last '.' in the domain portion that splits a
/// non-empty subdomain from a non-empty TLD, then trims trailing non-word
/// characters to satisfy \b.  This replicates Python's backtracking over
/// `[^\s@]+\.[^\s@]+`.
private func tryEmail(
    _ v: String.UnicodeScalarView,
    from i: String.UnicodeScalarView.Index
) -> String.UnicodeScalarView.Index? {
    var j = i

    guard j < v.endIndex && isEmailChar(v[j]) else { return nil }
    while j < v.endIndex && isEmailChar(v[j]) { j = v.index(after: j) }

    guard j < v.endIndex && v[j].value == 0x40 else { return nil }
    j = v.index(after: j)

    let domainStart = j
    guard j < v.endIndex && isEmailChar(v[j]) else { return nil }
    while j < v.endIndex && isEmailChar(v[j]) { j = v.index(after: j) }
    let domainEnd = j

    // This replicates Python's greedy [^\s@]+ backtracking to split domain from TLD.
    var lastDotIdx: String.UnicodeScalarView.Index? = nil
    var k = domainStart
    while k < domainEnd {
        if v[k].value == 0x2E /* . */ {
            if k > domainStart && v.index(after: k) < domainEnd {
                lastDotIdx = k
            }
        }
        k = v.index(after: k)
    }
    guard let dotIdx = lastDotIdx else { return nil }

    let tldStart = v.index(after: dotIdx)
    guard tldStart < domainEnd else { return nil }  // TLD must be non-empty

    // Python backtracks [^\s@]+ until \b is satisfied; we replicate this by
    // shrinking `end` until the character at `end-1` is a word char.
    var end = domainEnd
    while end > tldStart {
        let prev = v.index(before: end)
        if isWordChar(v[prev]) { break }
        end = prev
    }
    guard end > tldStart else { return nil }

    guard isWordChar(v[v.index(before: end)]) && isWBEnd(v, at: end) else { return nil }

    return end
}
