// Intent-span selection layer (distill_plus_converter.py): QUANTITY_VALUE_RE full match of a trailer value.

import Foundation

/// Mirror Python's `QUANTITY_VALUE_RE.fullmatch(value)`.
///
/// Pattern: `^[€£$]?\d+(?:[.,]\d+)?(?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}$`
func quantityValueREFullmatch(_ value: String) -> Bool {
    let sc = Array(value.unicodeScalars)
    let n = sc.count
    guard n > 0 else { return false }
    var i = 0

    // Optional currency symbol
    if i < n && (sc[i].value == 0x20AC || sc[i].value == 0xA3 || sc[i].value == 0x24) { i += 1 }
    guard i < n && sc[i].value >= 0x30 && sc[i].value <= 0x39 else { return false }
    while i < n && sc[i].value >= 0x30 && sc[i].value <= 0x39 { i += 1 }
    if i < n && (sc[i].value == 0x2C || sc[i].value == 0x2E) {
        let saved = i; i += 1
        if i < n && sc[i].value >= 0x30 && sc[i].value <= 0x39 {
            while i < n && sc[i].value >= 0x30 && sc[i].value <= 0x39 { i += 1 }
        } else { i = saved }
    }
    var unitCount = 0
    while unitCount < 3 && i < n {
        guard isPythonWhitespace(sc[i]) else { break }
        let savedI = i
        while i < n && isPythonWhitespace(sc[i]) { i += 1 }
        guard i < n else { i = savedI; break }
        let v = sc[i].value
        guard (v >= 0x41 && v <= 0x5A) || (v >= 0x61 && v <= 0x7A) || v == 0x25 else {
            i = savedI; break
        }
        i += 1
        while i < n {
            let vv = sc[i].value
            if (vv >= 0x41 && vv <= 0x5A) || (vv >= 0x61 && vv <= 0x7A)
                || (vv >= 0x30 && vv <= 0x39) || vv == 0x25 || vv == 0x2E
                || vv == 0x5F || vv == 0x2F || vv == 0x2D {
                i += 1
            } else { break }
        }
        unitCount += 1
    }
    return i == n
}
