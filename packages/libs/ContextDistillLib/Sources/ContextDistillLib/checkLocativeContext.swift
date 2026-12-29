// Intent-span selection layer (distill_plus_converter.py): source-context check for place and country trailer values.

import Foundation

// Locative and entity cue keyword lists (mirrors Python regex groups).
private let locativeCueWords: [String] = [
    "in", "at", "from", "to", "near", "around", "inside", "outside",
    "visited", "visiting", "located", "based", "lives", "lived", "moved",
    "travelled", "traveled", "traveling",
]

/// Mirrors Python's place/country context validation.
func checkLocativeContext(
    scalars: [Unicode.Scalar],
    value: String,
    label: String,
    occurrences: [(start: Int, end: Int)]
) -> String? {
    let cue = hasLocativeCue(scalars: scalars, value: value)
    let explicit = hasExplicitLabel(scalars: scalars, label: label, value: value)
    if !cue && !explicit { return "unsafe-locative-context" }
    return nil
}

/// Checks for LOCATIVE_CUE word followed by optional "the " then the place value.
private func hasLocativeCue(scalars: [Unicode.Scalar], value: String) -> Bool {
    for cue in locativeCueWords {
        if searchCuePrecededByWordBoundary(scalars: scalars, cue: cue, value: value, optionalThe: true) {
            return true
        }
    }
    return false
}

/// Checks for `\blabel\s*(?:is|:)?\s*value\b`.
private func hasExplicitLabel(scalars: [Unicode.Scalar], label: String, value: String) -> Bool {
    let n = scalars.count
    let labelSc = Array(label.unicodeScalars)
    let valueSc = Array(value.unicodeScalars)
    let labelLen = labelSc.count
    let valueLen = valueSc.count

    for i in 0 ..< n {
        if i > 0 && isPythonWordChar(scalars[i - 1]) { continue }
        guard i + labelLen <= n else { continue }
        var matched = true
        for k in 0 ..< labelLen {
            if !pyIgnoreCaseEqual(scalars[i + k], labelSc[k]) { matched = false; break }
        }
        guard matched else { continue }
        var j = i + labelLen
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        if j < n {
            let jv = scalars[j].value, j1v = j + 1 < n ? scalars[j+1].value : 0
            let isWord = (jv == 0x69 || jv == 0x49) && (j1v == 0x73 || j1v == 0x53)
            if j + 2 <= n && isWord {
                j += 2
            } else if scalars[j].value == 0x3A {
                j += 1
            }
        }
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        guard j + valueLen <= n else { continue }
        var vmatch = true
        for k in 0 ..< valueLen {
            if !pyIgnoreCaseEqual(scalars[j + k], valueSc[k]) { vmatch = false; break }
        }
        guard vmatch else { continue }
        let endIdx = j + valueLen
        if endIdx < n && isPythonWordChar(scalars[endIdx]) { continue }
        return true
    }
    return false
}
