// Hand-written scanner for GREETING_ONLY_RE; no regex engine.

import Foundation

// MARK: - GREETING_ONLY_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:hi|hello|hey|good morning|good afternoon|good evening|
//           thanks|thank you|bye|goodbye)(?:\s+(?:there|for now|so much))?[!,.\s]*$
// Anchored at ^ and $.  Returns 0 or 1 match (whole string).

/// finditer for GREETING_ONLY_RE.
public func greetingOnlyREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    let greetings = ["good morning", "good afternoon", "good evening",
                     "thank you", "goodbye",
                     "hello", "thanks", "bye", "hey", "hi"]
    var matched = false
    for g in greetings {
        var j = i
        if matchWordCI(scalars, at: &j, g) { i = j; matched = true; break }
    }
    guard matched else { return [] }
    var j = i
    let wsStart = j
    while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
    // A suffix is taken only when whitespace precedes it. If none matches, `i`
    // stays at the end of the greeting and the trailing loop below takes the
    // whitespace.
    if j > wsStart {
        let suffixes = ["for now", "so much", "there"]
        for suf in suffixes {
            var k = j
            if matchWordCI(scalars, at: &k, suf) { i = k; break }
        }
    }
    while i < n {
        let v = scalars[i].value
        if isPythonWhitespace(scalars[i]) || v == 0x21 || v == 0x2C || v == 0x2E { i += 1 }
        else { break }
    }
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
