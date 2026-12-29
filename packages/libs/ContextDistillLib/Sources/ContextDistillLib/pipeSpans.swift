// Intent-atom layer (distill_plus_converter.py): pipe-separated spans.

import Foundation

// MARK: - pipeSpans

/// Splits `textSlice` on ` | ` separators.
///
/// Mirrors Python's ``_pipe_spans``.
func pipeSpans(_ textSlice: [Unicode.Scalar], base: Int) -> [(Int, Int, String)] {
    let separators = pipeSplitREFinditer(textSlice)

    func trimmedSpan(_ l: Int, _ r: Int) -> (Int, Int, String)? {
        var tl = l
        while tl < r && isPythonWhitespace(textSlice[tl]) { tl += 1 }
        var tr = r
        while tr > tl && isPythonWhitespace(textSlice[tr - 1]) { tr -= 1 }
        guard tr > tl else { return nil }
        return (base + tl, base + tr, scalarsToString(textSlice, tl ..< tr))
    }

    if separators.isEmpty {
        return trimmedSpan(0, textSlice.count).map { [$0] } ?? []
    }

    let bounds: [Int] = [0] + separators.map(\.end)
    let ends: [Int] = separators.map(\.start) + [textSlice.count]

    return zip(bounds, ends).compactMap { trimmedSpan($0, $1) }
}
