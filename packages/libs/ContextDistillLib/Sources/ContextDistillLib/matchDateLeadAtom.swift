// Intent-atom layer (distill_plus_converter.py): DATE_LEAD for atoms.

import Foundation

/// Returns `true` when `line` starts with a DATE_LEAD pattern.
///
/// Pattern (record_shape_classifier.py):
/// ``^\s*(?:\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2})?)?|\d{1,2}[/-]\d{1,2}[/-]\d{2,4})\b``
func matchDateLeadAtom(_ line: String) -> Bool {
    let sc = Array(line.unicodeScalars)
    let n = sc.count
    var i = 0
    while i < n && isPythonWhitespace(sc[i]) { i += 1 }
    guard i < n && isASCIIDigit(sc[i].value) else { return false }

    // ISO date: \d{4}-\d{2}-\d{2}
    var di = i
    var cnt = 0
    while di < n && isASCIIDigit(sc[di].value) { di += 1; cnt += 1 }
    if cnt == 4 && di < n && sc[di].value == 0x2D {
        di += 1; cnt = 0
        while di < n && isASCIIDigit(sc[di].value) { di += 1; cnt += 1 }
        if cnt == 2 && di < n && sc[di].value == 0x2D {
            di += 1; cnt = 0
            while di < n && isASCIIDigit(sc[di].value) { di += 1; cnt += 1 }
            if cnt == 2 {
                var end = di
                if end < n && sc[end].value == 0x54 {
                    var ti = end + 1; cnt = 0
                    while ti < n && isASCIIDigit(sc[ti].value) { ti += 1; cnt += 1 }
                    if cnt == 2 && ti < n && sc[ti].value == 0x3A {
                        ti += 1; cnt = 0
                        while ti < n && isASCIIDigit(sc[ti].value) { ti += 1; cnt += 1 }
                        if cnt == 2 {
                            end = ti
                            if end < n && sc[end].value == 0x3A {
                                var si = end + 1; cnt = 0
                                while si < n && isASCIIDigit(sc[si].value) { si += 1; cnt += 1 }
                                if cnt == 2 { end = si }
                            }
                        }
                    }
                }
                let afterIsNonWord = end >= n || !isPythonWordChar(sc[end])
                if afterIsNonWord { return true }
            }
        }
    }

    // Short date: \d{1,2}[/-]\d{1,2}[/-]\d{2,4}\b
    di = i; cnt = 0
    while di < n && isASCIIDigit(sc[di].value) && cnt < 2 { di += 1; cnt += 1 }
    if cnt >= 1 && di < n && (sc[di].value == 0x2F || sc[di].value == 0x2D) {
        di += 1; cnt = 0
        while di < n && isASCIIDigit(sc[di].value) && cnt < 2 { di += 1; cnt += 1 }
        if cnt >= 1 && di < n && (sc[di].value == 0x2F || sc[di].value == 0x2D) {
            di += 1; cnt = 0
            while di < n && isASCIIDigit(sc[di].value) && cnt < 4 { di += 1; cnt += 1 }
            if cnt >= 2 {
                let afterIsNonWord = di >= n || !isPythonWordChar(sc[di])
                if afterIsNonWord { return true }
            }
        }
    }
    return false
}
