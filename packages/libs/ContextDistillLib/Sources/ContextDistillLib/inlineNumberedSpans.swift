// Intent-atom layer (distill_plus_converter.py): inline numbered-item spans.

import Foundation

// MARK: - inlineNumberedSpans

/// Splits a line with inline ``1. 2. 3.`` lists.
///
/// Mirrors Python's ``_inline_numbered_spans``. Returns empty when < 3 markers.
func inlineNumberedSpans(_ textSlice: [Unicode.Scalar], base: Int) -> [(Int, Int, String)] {
    let markers = inlineNumberedREFinditer(textSlice)
    guard markers.count >= 3 else { return [] }

    // Python: match.start("marker") — the start of the digit run.
    // INLINE_NUMBERED_RE: (?:^|\s)(?P<marker>\d+[.)]\s+)
    // If match.start == 0 (anchored at ^), marker starts at 0.
    // Otherwise the leading \s consumed one char, so marker starts at m.start+1.
    func markerStart(_ m: MatchResult) -> Int {
        m.start == 0 ? 0 : m.start + 1
    }

    func trimmedSpan(_ l: Int, _ r: Int) -> (Int, Int, String)? {
        var tl = l
        while tl < r && isPythonWhitespace(textSlice[tl]) { tl += 1 }
        var tr = r
        while tr > tl && isPythonWhitespace(textSlice[tr - 1]) { tr -= 1 }
        guard tr > tl else { return nil }
        return (base + tl, base + tr, scalarsToString(textSlice, tl ..< tr))
    }

    var result: [(Int, Int, String)] = []

    let firstMS = markerStart(markers[0])
    if firstMS > 0, let s = trimmedSpan(0, firstMS) {
        result.append(s)
    }

    for (i, marker) in markers.enumerated() {
        let left = markerStart(marker)
        let right = i + 1 < markers.count ? markerStart(markers[i + 1]) : textSlice.count
        if let s = trimmedSpan(left, right) { result.append(s) }
    }
    return result
}
