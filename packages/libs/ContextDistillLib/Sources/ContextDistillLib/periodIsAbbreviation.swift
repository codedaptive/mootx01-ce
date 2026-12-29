// Intent-atom layer (distill_plus_converter.py): abbreviation periods that do not end a sentence.

import Foundation

// MARK: - ABBREVIATIONS
// Mirrors ABBREVIATIONS in distill_plus_converter.py.
private let abbreviations: Set<String> = [
    "dr", "e.g", "i.e", "jr", "mr", "mrs", "ms", "prof", "sr", "u.s",
    "u.k", "vs",
]

// MARK: - periodIsAbbreviation

/// Returns `true` when the period at `index` in `scalars` is an abbreviation,
/// not a sentence boundary.
///
/// Mirrors Python's ``_period_is_abbreviation``.
func periodIsAbbreviation(_ scalars: [Unicode.Scalar], at index: Int) -> Bool {
    let n = scalars.count

    var lineStart = 0
    var j = index - 1
    while j >= 0 {
        if scalars[j].value == 0x0A { lineStart = j + 1; break }
        j -= 1
    }

    // Numbered-item-marker check: fullmatch \s*(?:[A-Za-z][A-Za-z ]{0,24}:\s*)?\d+\.
    // Only succeeds when the period is at exactly `index` (line_prefix ends with digit then .)
    do {
        var pi = lineStart
        while pi < index && isPythonWhitespace(scalars[pi]) { pi += 1 }
        let savedPI = pi
        if pi < index && isASCIIAlpha(scalars[pi].value) {
            pi += 1
            var labelLen = 0
            while pi < index && labelLen < 24 {
                let v = scalars[pi].value
                if isASCIIAlpha(v) || v == 0x20 { pi += 1; labelLen += 1 } else { break }
            }
            if pi < index && scalars[pi].value == 0x3A {
                pi += 1
                while pi < index && isPythonWhitespace(scalars[pi]) { pi += 1 }
            } else {
                pi = savedPI
            }
        }
        let digitStart = pi
        while pi < index && isASCIIDigit(scalars[pi].value) { pi += 1 }
        if pi > digitStart && pi == index && scalars[pi].value == 0x2E {
            var fi = index + 1
            while fi < n && isPythonWhitespace(scalars[fi]) { fi += 1 }
            if fi < n { return true }
        }
    }

    // Consecutive-single-letter check: (?:\b[A-Za-z]\.){2,} ending at index
    do {
        let prefStart = max(0, index - 24)
        var singleCount = 0
        var jj = index
        while jj >= prefStart + 1 {
            if scalars[jj].value == 0x2E && isASCIIAlpha(scalars[jj - 1].value) {
                let before = jj - 1
                if before == 0 || !isASCIIAlpha(scalars[before - 1].value) {
                    singleCount += 1
                    jj -= 2
                } else { break }
            } else { break }
        }
        if singleCount >= 2 { return true }
    }

    // Known-abbreviation and single-letter checks
    do {
        let prefStart = max(0, index - 24)
        var ti = index - 1
        while ti >= prefStart {
            let v = scalars[ti].value
            if isASCIIAlpha(v) || v == 0x2E { ti -= 1 } else { break }
        }
        let tokenStart = ti + 1
        if tokenStart < index {
            var tokenSc: [Unicode.Scalar] = []
            for k in tokenStart ..< index {
                let v = scalars[k].value
                let lo = (isASCIIUpper(v)) ? Unicode.Scalar(v + 0x20)! : scalars[k]
                tokenSc.append(lo)
            }
            let token = scalarsToString(tokenSc)
            if abbreviations.contains(token) { return true }
            let firstPart: String
            if let dotRange = token.range(of: ".") {
                firstPart = String(token[..<dotRange.lowerBound])
            } else {
                firstPart = token
            }
            if firstPart.unicodeScalars.count == 1 {
                var fi = index + 1
                while fi < n && isPythonWhitespace(scalars[fi]) { fi += 1 }
                if fi < n && pyIsUpper(scalars[fi]) { return true }
            }
        }
    }
    return false
}
