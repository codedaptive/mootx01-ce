// Hand-written scanner for ASSISTANT_BOILERPLATE_RE; no regex engine.

import Foundation

// MARK: - ASSISTANT_BOILERPLATE_RE  (re.IGNORECASE | re.DOTALL)
// Three alternatives, all anchored at ^ and $, with DOTALL (. matches \n).
// Alt 1: ^\s*(?:certainly|sure|of course)[.!,:\s]*(?:i(?:'d| will) be happy to)?\s*$
// Alt 2: ^\s*i hope this helps[.!?\s]*$
// Alt 3: ^\s*let me know if you (?:have|need)(?: any)? (?:questions|anything(?: else)?)[.!?\s]*$
//
// finditer returns 0 or 1 match (whole-string match if any alt matches).

/// finditer for ASSISTANT_BOILERPLATE_RE.
public func assistantBoilerplateREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count

    func consumeWhitespace(_ i: inout Int) {
        while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    }
    // DOTALL: all chars match . (but our scanner doesn't use . directly)

    do {
        var i = 0
        consumeWhitespace(&i)
        var j = i
        let openers = ["of course", "certainly", "sure"]
        var opened = false
        for op in openers {
            j = i
            if matchWordCI(scalars, at: &j, op) { opened = true; break }
        }
        if opened {
            while j < n {
                let v = scalars[j].value
                if isPythonWhitespace(scalars[j]) || v == 0x2E || v == 0x21
                   || v == 0x2C || v == 0x3A { j += 1 } else { break }
            }
            var k = j
            if matchWordCI(scalars, at: &k, "i") {
                var l = k
                let contrs = [" will", "'d"]
                var contrMatched = false
                for c in contrs {
                    l = k
                    if matchWordCI(scalars, at: &l, c) { contrMatched = true; break }
                }
                if contrMatched && matchWordCI(scalars, at: &l, " be happy to") {
                    j = l
                }
            }
            consumeWhitespace(&j)
            if j == n {
                return [MatchResult(start: 0, end: n, groups: [])]
            }
        }
    }
    do {
        var i = 0
        consumeWhitespace(&i)
        if matchWordCI(scalars, at: &i, "i hope this helps") {
            while i < n {
                let v = scalars[i].value
                if isPythonWhitespace(scalars[i]) || v == 0x2E || v == 0x21 || v == 0x3F {
                    i += 1
                } else { break }
            }
            if i == n { return [MatchResult(start: 0, end: n, groups: [])] }
        }
    }
    do {
        var i = 0
        consumeWhitespace(&i)
        if matchWordCI(scalars, at: &i, "let me know if you ") {
            if matchWordCI(scalars, at: &i, "have") || matchWordCI(scalars, at: &i, "need") {
                var j = i
                if matchWordCI(scalars, at: &j, " any") { i = j }
                guard i < n && scalars[i].value == 0x20 else { return [] }
                i += 1
                let opts = ["questions", "anything else", "anything"]
                var optMatched = false
                for opt in opts {
                    var k = i
                    if matchWordCI(scalars, at: &k, opt) { i = k; optMatched = true; break }
                }
                guard optMatched else { return [] }
                while i < n {
                    let v = scalars[i].value
                    if isPythonWhitespace(scalars[i]) || v == 0x2E || v == 0x21 || v == 0x3F {
                        i += 1
                    } else { break }
                }
                if i == n { return [MatchResult(start: 0, end: n, groups: [])] }
            }
        }
    }
    return []
}
