// Intent-span selection layer (distill_plus_converter.py): trailer field splitting.

import Foundation

/// Splits the trailer inner string on commas that are followed by a field label.
///
/// Mirror: Python ``re.split(r",\s*(?=[A-Za-z][A-Za-z0-9_-]*\s*:)", s)``
func splitTrailerFields(_ s: String) -> [String] {
    let sc = Array(s.unicodeScalars)
    let n = sc.count
    var parts: [String] = []
    var segStart = 0

    var i = 0
    while i < n {
        if sc[i].value == 0x2C {  // comma
            var j = i + 1
            while j < n && isPythonWhitespace(sc[j]) { j += 1 }
            if isFieldLabelStart(sc, at: j, limit: n) {
                parts.append(scalarsToString(Array(sc[segStart ..< i])))
                segStart = i + 1
            }
        }
        i += 1
    }
    parts.append(scalarsToString(Array(sc[segStart...])))
    return parts
}

/// Returns true when `sc[at...]` starts a trailer field label: `[A-Za-z][A-Za-z0-9_-]*\s*:`.
private func isFieldLabelStart(_ sc: [Unicode.Scalar], at start: Int, limit: Int) -> Bool {
    guard start < limit else { return false }
    let v0 = sc[start].value
    guard (v0 >= 0x41 && v0 <= 0x5A) || (v0 >= 0x61 && v0 <= 0x7A) else { return false }
    var i = start + 1
    while i < limit {
        let v = sc[i].value
        if (v >= 0x41 && v <= 0x5A) || (v >= 0x61 && v <= 0x7A)
            || (v >= 0x30 && v <= 0x39) || v == 0x5F || v == 0x2D {
            i += 1
        } else { break }
    }
    while i < limit && isPythonWhitespace(sc[i]) { i += 1 }
    return i < limit && sc[i].value == 0x3A
}
