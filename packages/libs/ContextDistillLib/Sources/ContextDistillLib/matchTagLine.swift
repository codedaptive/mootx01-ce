// Shape-classifier scanner (record_shape_classifier.py): TAG_LINE.

import Foundation

/// True for ASCII letters A–Z or a–z.
@inline(__always)
private func isLetter(_ s: Unicode.Scalar) -> Bool {
    let v = s.value
    return (v >= 0x41 && v <= 0x5A) || (v >= 0x61 && v <= 0x7A)
}

/// True for [A-Za-z0-9_ -]: characters allowed inside TAG_LINE's captured group.
@inline(__always)
private func isTagBodyChar(_ s: Unicode.Scalar) -> Bool {
    let v = s.value
    return (v >= 0x41 && v <= 0x5A) || (v >= 0x61 && v <= 0x7A) ||
           (v >= 0x30 && v <= 0x39) || v == 0x5F || v == 0x20 || v == 0x2D
}

// MARK: - TAG_LINE scanner
// Python:  TAG_LINE = re.compile(r"^\s*([A-Za-z][A-Za-z0-9_ -]{0,23}):\s*(.*)$")
//
// group(1) captures [A-Za-z][A-Za-z0-9_ -]{0,23} then .strip().lower() is applied.
// group(2) captures everything after the optional whitespace following ':'.
//
// Python str.strip() removes leading and trailing whitespace in the isspace() set.
// The captured group can have trailing spaces (e.g. "Section A " before the ':'),
// which strip() removes. matchTagLine strips them with pyStrip, which uses
// isPythonWhitespace, so Swift and Python trim the same scalars.

/// Returns `(tag, body)` when `line` matches TAG_LINE, where
/// `tag = group(1).strip().lower()` and `body = group(2)`.
/// Returns nil when the pattern does not match.
///
/// Mirrors TAG_LINE.match(line) in record_shape_classifier.py.
func matchTagLine(_ line: String) -> (tag: String, body: String)? {
    let v = line.unicodeScalars
    var i = v.startIndex

    while i < v.endIndex && isPythonWhitespace(v[i]) { i = v.index(after: i) }

    guard i < v.endIndex && isLetter(v[i]) else { return nil }

    let tagStart = i
    i = v.index(after: i)  // consume the first letter

    // [A-Za-z0-9_ -]{0,23}: up to 23 additional tag-body characters
    var extra = 0
    while i < v.endIndex && extra < 23 && isTagBodyChar(v[i]) {
        i = v.index(after: i)
        extra += 1
    }
    let tagEnd = i  // end of group(1) raw text

    guard i < v.endIndex && v[i].value == 0x3A /* : */ else { return nil }
    i = v.index(after: i)  // consume ':'

    while i < v.endIndex && isPythonWhitespace(v[i]) { i = v.index(after: i) }

    // group(1).strip().lower(): the leading whitespace was already consumed by the
    // required [A-Za-z], so only trailing spaces in the matched region need trimming.
    let tag = String(String.UnicodeScalarView(pyStrip(Array(v[tagStart..<tagEnd])))).lowercased()

    let body = String(v[i...])

    return (tag: tag, body: body)
}
