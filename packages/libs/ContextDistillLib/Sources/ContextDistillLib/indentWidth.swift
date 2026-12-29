// Intent-atom layer (distill_plus_converter.py): indent width of a visible line.

import Foundation

// MARK: - indentWidth

/// Returns the visual indent width of `visible` in spaces (tabs = 4 spaces).
///
/// Mirrors Python's ``_indent_width``.
func indentWidth(_ visible: String) -> Int {
    var width = 0
    for s in visible.unicodeScalars {
        if s.value == 0x09 { width += 4 }
        else if s.value == 0x20 { width += 1 }
        else { break }
    }
    return width
}
