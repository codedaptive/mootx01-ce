// Shape-classifier scanner (record_shape_classifier.py): BULLET_LEAD.

import Foundation

// MARK: - BULLET_LEAD scanner
// Python: BULLET_LEAD = re.compile(r"^\s*(?:[-*+]\s+|\d+[.)]\s+)")

/// Returns true when `line` starts with optional whitespace followed by a
/// list-item bullet marker ([-*+] or numbered) and at least one space.
///
/// Mirrors `bool(BULLET_LEAD.match(line))` in record_shape_classifier.py.
func matchBulletLead(_ line: String) -> Bool {
    let v = line.unicodeScalars
    var i = v.startIndex
    while i < v.endIndex && isPythonWhitespace(v[i]) { i = v.index(after: i) }
    guard i < v.endIndex else { return false }

    let ch = v[i].value

    if ch == 0x2D || ch == 0x2A || ch == 0x2B {
        let next = v.index(after: i)
        return next < v.endIndex && isPythonWhitespace(v[next])
    }

    if isDigit(v[i]) {
        var j = i
        while j < v.endIndex && isDigit(v[j]) { j = v.index(after: j) }
        guard j < v.endIndex && (v[j].value == 0x2E || v[j].value == 0x29) else { return false }
        let afterMark = v.index(after: j)
        return afterMark < v.endIndex && isPythonWhitespace(v[afterMark])
    }

    return false
}
