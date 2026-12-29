// Hand-written scanner for QUANTITY_VALUE_RE; no regex engine.

import Foundation

// MARK: - QUANTITY_VALUE_RE
// Pattern: ^[€£$]?\d+(?:[.,]\d+)?(?:\s+[A-Za-z%][A-Za-z0-9%._/-]*){0,3}$
// Anchored at ^ and $.  Returns 0 or 1 match.

/// finditer for QUANTITY_VALUE_RE.
public func quantityValueREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    if i < n {
        let v = scalars[i].value
        if v == 0x20AC /* € */ || v == 0xA3 /* £ */ || v == 0x24 /* $ */ { i += 1 }
    }
    guard i < n && pyIsDigit(scalars[i]) else { return [] }
    while i < n && pyIsDigit(scalars[i]) { i += 1 }
    if i < n && (scalars[i].value == 0x2E || scalars[i].value == 0x2C)
       && i + 1 < n && pyIsDigit(scalars[i + 1]) {
        i += 1
        while i < n && pyIsDigit(scalars[i]) { i += 1 }
    }
    for _ in 0 ..< 3 {
        guard i < n && isPythonWhitespace(scalars[i]) else { break }
        var j = i
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        guard j < n else { break }
        let v = scalars[j].value
        guard isASCIIAlpha(v) || v == 0x25 /* % */ else { break }
        j += 1
        while j < n {
            let sv = scalars[j].value
            if isASCIIAlnum(sv) || sv == 0x25 || sv == 0x2E || sv == 0x5F
               || sv == 0x2F || sv == 0x2D { j += 1 } else { break }
        }
        i = j
    }
    // $
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
