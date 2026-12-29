// Hand-written scanner for GREETING_PREFIX_RE; no regex engine.

import Foundation

/// finditer for GREETING_PREFIX_RE.
public func greetingPrefixREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    var matchedGreeting = false
    var needTrailingPunct = false  // true for thanks/thank you branch
    let greetings1 = ["good morning", "good afternoon", "good evening",
                      "hello", "hey", "hi"]  // longer first for greedy prefix
    let greetings2 = ["thank you", "thanks"]
    for g in greetings1 {
        var j = i
        if matchWordCI(scalars, at: &j, g) {
            i = j
            matchedGreeting = true
            break
        }
    }
    if !matchedGreeting {
        for g in greetings2 {
            var j = i
            if matchWordCI(scalars, at: &j, g) {
                i = j
                matchedGreeting = true
                needTrailingPunct = true
                break
            }
        }
    }
    guard matchedGreeting else { return [] }
    if !needTrailingPunct {
        var j = i
        let wsStart = j
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        if j > wsStart {
            var k = j
            if matchWordCI(scalars, at: &k, "there") {
                i = k
            }
            // If "there" didn't match, ws was not consumed (backtrack).
        }
        while i < n {
            let v = scalars[i].value
            if isPythonWhitespace(scalars[i]) || v == 0x21 || v == 0x2C || v == 0x2E {
                i += 1
            } else { break }
        }
        return [MatchResult(start: 0, end: i, groups: [])]
    } else {
        var j = i
        let wsStart = j
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        if j > wsStart {
            var k = j
            if matchWordCI(scalars, at: &k, "so much") { i = k } // consumed ws + "so much"
            // else backtrack ws
        }
        let punctStart = i
        while i < n {
            let v = scalars[i].value
            if isPythonWhitespace(scalars[i]) || v == 0x21 || v == 0x2C || v == 0x2E {
                i += 1
            } else { break }
        }
        guard i > punctStart else { return [] }
        return [MatchResult(start: 0, end: i, groups: [])]
    }
}
