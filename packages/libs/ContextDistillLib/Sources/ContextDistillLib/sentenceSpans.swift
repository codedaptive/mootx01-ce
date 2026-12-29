// Intent-atom layer (distill_plus_converter.py): sentence spans.

import Foundation

// MARK: - sentenceSpans

/// Splits `textSlice` into sentence spans.
///
/// Mirrors Python's ``_sentence_spans``.
/// Returns `(start_cp, end_cp, text_str)` where offsets are `base + local`.
func sentenceSpans(_ textSlice: [Unicode.Scalar], base: Int = 0) -> [(Int, Int, String)] {
    var spans: [(Int, Int, String)] = []
    let n = textSlice.count
    var start = 0

    func emit(from sl: Int, to el: Int) {
        var l = sl
        while l < el && isPythonWhitespace(textSlice[l]) { l += 1 }
        var r = el
        while r > l && isPythonWhitespace(textSlice[r - 1]) { r -= 1 }
        if r > l {
            spans.append((base + l, base + r, scalarsToString(textSlice, l ..< r)))
        }
    }

    for index in 0 ..< n {
        let v = textSlice[index].value

        // Newline boundary: previous visible char is sentence-ender
        if v == 0x0A {
            var prev = index - 1
            while prev >= 0 && isPythonWhitespace(textSlice[prev]) { prev -= 1 }
            if prev >= 0 {
                let pv = textSlice[prev].value
                if pv == 0x2E || pv == 0x21 || pv == 0x3F
                    || pv == 0x3002 || pv == 0xFF01 || pv == 0xFF1F {
                    emit(from: start, to: index + 1)
                    start = index + 1
                }
            }
            continue
        }

        // CJK full-width sentence enders
        if v == 0x3002 || v == 0xFF01 || v == 0xFF1F {
            emit(from: start, to: index + 1)
            start = index + 1
            continue
        }

        // ASCII sentence enders: .!? followed by space (or end), not abbreviation
        if v == 0x2E || v == 0x21 || v == 0x3F {
            let followedBySpace = (index + 1 == n || isPythonWhitespace(textSlice[index + 1]))
            let abbrev = (v == 0x2E && periodIsAbbreviation(textSlice, at: index))
            if followedBySpace && !abbrev {
                emit(from: start, to: index + 1)
                start = index + 1
            }
        }
    }

    if start < n { emit(from: start, to: n) }
    return spans
}
