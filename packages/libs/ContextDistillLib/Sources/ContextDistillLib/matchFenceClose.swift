// Intent-atom layer (distill_plus_converter.py): code-fence close test.

import Foundation

/// Returns `true` when `visible` matches a fence-close for `char`.
/// Pattern: ``^\s*{char}{3,}\s*$``
func matchFenceClose(_ visible: String, char: UInt32) -> Bool {
    let sc = Array(visible.unicodeScalars)
    let n = sc.count
    var i = 0
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    let fStart = i
    while i < n && sc[i].value == char { i += 1 }
    guard i - fStart >= 3 else { return false }
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    return i == n
}
