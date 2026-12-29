// Hand-written scanner for DIALOGUE_FILLER_ONLY_RE; no regex engine.

import Foundation

// MARK: - DIALOGUE_FILLER_ONLY_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:exactly|precisely|absolutely|sure|right|okay|ok|
//           oh[, ]+tell me about it|
//           that(?:'s| is) (?:great|wonderful|lovely|fantastic)(?: to hear)?)[!.\s]*$

/// finditer for DIALOGUE_FILLER_ONLY_RE.
public func dialogueFillerOnlyREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    let simpleWords = ["absolutely", "precisely", "exactly", "right", "okay", "sure", "ok"]
    var matched = false
    for w in simpleWords {
        var j = i
        if matchWordCI(scalars, at: &j, w) { i = j; matched = true; break }
    }
    if !matched {
        var j = i
        if matchWordCI(scalars, at: &j, "oh") {
            var k = j
            while k < n && (scalars[k].value == 0x2C || scalars[k].value == 0x20) { k += 1 }
            if k > j && matchWordCI(scalars, at: &k, "tell me about it") {
                i = k; matched = true
            }
        }
    }
    if !matched {
        var j = i
        if matchWordCI(scalars, at: &j, "that") {
            var k = j
            if matchWordCI(scalars, at: &k, "'s") || matchWordCI(scalars, at: &k, " is") {
                while k < n && scalars[k].value == 0x20 { k += 1 }
                let feelings = ["wonderful", "fantastic", "lovely", "great"]
                var feelMatched = false
                for f in feelings {
                    var l = k
                    if matchWordCI(scalars, at: &l, f) {
                        k = l; feelMatched = true; break
                    }
                }
                if feelMatched {
                    var l = k
                    if matchWordCI(scalars, at: &l, " to hear") { k = l }
                    i = k; matched = true
                }
            }
        }
    }
    guard matched else { return [] }
    while i < n {
        let v = scalars[i].value
        if isPythonWhitespace(scalars[i]) || v == 0x21 || v == 0x2E { i += 1 } else { break }
    }
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
