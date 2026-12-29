// Intent-atom layer (distill_plus_converter.py): physical lines with their offsets.

import Foundation

// MARK: - physicalLines

/// Returns exact physical-line spans including each line terminator.
///
/// Mirrors Python's ``_physical_lines``.
///
/// - Returns: Triples of `(lineStart, lineEnd, visibleText)` where `lineEnd`
///   includes the `\n` and `visibleText` has trailing `\r\n` stripped.
func physicalLines(
    _ scalars: [Unicode.Scalar],
    start: Int = 0,
    stop: Int? = nil
) -> [(Int, Int, String)] {
    let stopIdx = stop ?? scalars.count
    var result: [(Int, Int, String)] = []
    var cursor = start
    while cursor < stopIdx {
        var newline = -1
        var i = cursor
        while i < stopIdx {
            if scalars[i].value == 0x0A { newline = i; break }
            i += 1
        }
        let lineEnd = newline < 0 ? stopIdx : newline + 1
        var visEnd = lineEnd
        while visEnd > cursor && (scalars[visEnd - 1].value == 0x0A || scalars[visEnd - 1].value == 0x0D) {
            visEnd -= 1
        }
        let visible = scalarsToString(scalars, cursor ..< visEnd)
        result.append((cursor, lineEnd, visible))
        cursor = lineEnd
    }
    return result
}
