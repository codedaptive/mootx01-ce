// Intent-atom layer (distill_plus_converter.py): list-line test.

import Foundation

// MARK: - isListLine

/// Returns `true` when `visible` starts with a list marker.
///
/// Mirrors Python's ``_is_list_line`` using BULLET_LEAD from record_shape_classifier.py.
/// Pattern: ``^\s*(?:[-*+]\s+|\d+[.)]\s+)``
func isListLine(_ visible: String) -> Bool {
    let sc = Array(visible.unicodeScalars)
    let n = sc.count
    var i = 0
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    guard i < n else { return false }
    let v = sc[i].value
    if v == 0x2D || v == 0x2A || v == 0x2B {
        i += 1
        return i < n && isPythonWhitespace(sc[i])
    }
    guard isASCIIDigit(v) else { return false }
    while i < n && isASCIIDigit(sc[i].value) { i += 1 }
    guard i < n && (sc[i].value == 0x2E || sc[i].value == 0x29) else { return false }
    i += 1
    return i < n && isPythonWhitespace(sc[i])
}
