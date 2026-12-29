// Intent-span selection layer (distill_plus_converter.py): cue-word search before a value.

import Foundation

/// Searches for `\bcue\s+(?:the\s+)?value\b` (case-insensitive).
func searchCuePrecededByWordBoundary(
    scalars: [Unicode.Scalar],
    cue: String,
    value: String,
    optionalThe: Bool
) -> Bool {
    let n = scalars.count
    let cueSc = Array(cue.unicodeScalars)
    let valueSc = Array(value.unicodeScalars)
    let cueLen = cueSc.count
    let valueLen = valueSc.count

    for i in 0 ..< n {
        if i > 0 && isPythonWordChar(scalars[i - 1]) { continue }
        guard i + cueLen <= n else { continue }
        var cMatch = true
        for k in 0 ..< cueLen {
            if !pyIgnoreCaseEqual(scalars[i + k], cueSc[k]) { cMatch = false; break }
        }
        guard cMatch else { continue }
        let afterCue = i + cueLen
        if afterCue < n && isPythonWordChar(scalars[afterCue]) { continue }
        var j = afterCue
        guard j < n && isPythonWhitespace(scalars[j]) else { continue }
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        if optionalThe && j + 3 <= n
            && (scalars[j].value == 0x74 || scalars[j].value == 0x54)
            && (scalars[j+1].value == 0x68 || scalars[j+1].value == 0x48)
            && (scalars[j+2].value == 0x65 || scalars[j+2].value == 0x45)
            && (j + 3 >= n || isPythonWhitespace(scalars[j+3])) {
            j += 3
            while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        }
        guard j + valueLen <= n else { continue }
        var vMatch = true
        for k in 0 ..< valueLen {
            if !pyIgnoreCaseEqual(scalars[j + k], valueSc[k]) { vMatch = false; break }
        }
        guard vMatch else { continue }
        let endIdx = j + valueLen
        if endIdx < n && isPythonWordChar(scalars[endIdx]) { continue }
        return true
    }
    return false
}
