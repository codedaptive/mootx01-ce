// Intent-span selection layer (distill_plus_converter.py): DATE_RE full match of a trailer value.

import Foundation

// MARK: - DATE_RE fullmatch / QUANTITY_VALUE_RE fullmatch

/// Mirror Python's `DATE_RE.fullmatch(value)` for trailer date validation.
///
/// Pattern: \b(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4}|\d{4})\b
/// For fullmatch we require the entire string to match.
func dateREFullmatch(_ value: String) -> Bool {
    let sc = Array(value.unicodeScalars)
    let n = sc.count
    guard n > 0 else { return false }

    func isDigit(_ i: Int) -> Bool { i < n && sc[i].value >= 0x30 && sc[i].value <= 0x39 }

    let i = 0
    var j = i
    var cnt = 0
    while j < n && isDigit(j) { j += 1; cnt += 1 }
    if cnt == 4 && j < n && sc[j].value == 0x2D {
        j += 1; cnt = 0
        while j < n && isDigit(j) { j += 1; cnt += 1 }
        if cnt == 2 && j < n && sc[j].value == 0x2D {
            j += 1; cnt = 0
            while j < n && isDigit(j) { j += 1; cnt += 1 }
            if cnt == 2 {
                if j < n && sc[j].value == 0x54 {
                    j += 1; cnt = 0
                    while j < n && isDigit(j) { j += 1; cnt += 1 }
                    if cnt == 2 && j < n && sc[j].value == 0x3A {
                        j += 1; cnt = 0
                        while j < n && isDigit(j) { j += 1; cnt += 1 }
                        if cnt == 2 {
                            if j < n && sc[j].value == 0x3A {
                                j += 1; cnt = 0
                                while j < n && isDigit(j) { j += 1; cnt += 1 }
                            }
                        } else { return false }
                    } else { return false }
                }
                if j == n { return true }
            }
        }
    }

    j = i; cnt = 0
    while j < n && isDigit(j) && cnt < 2 { j += 1; cnt += 1 }
    if cnt >= 1 && j < n && (sc[j].value == 0x2F || sc[j].value == 0x2D) {
        j += 1; cnt = 0
        while j < n && isDigit(j) && cnt < 2 { j += 1; cnt += 1 }
        if cnt >= 1 && j < n && (sc[j].value == 0x2F || sc[j].value == 0x2D) {
            j += 1; cnt = 0
            while j < n && isDigit(j) && cnt < 4 { j += 1; cnt += 1 }
            if cnt >= 2 && cnt <= 4 && j == n { return true }
        }
    }

    j = i; cnt = 0
    while j < n && isDigit(j) { j += 1; cnt += 1 }
    if cnt == 4 && j == n { return true }

    return false
}
