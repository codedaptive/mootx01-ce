// Hand-written scanner for TURN_FILLER_RE; no regex engine.

import Foundation

// MARK: - TURN_FILLER_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:acknowledged|noted|received|ok(?:ay)?|sure|thanks|thank you|
//           got it|understood|sounds good|great|perfect|exactly|absolutely|
//           you(?:'re| are) welcome)[.!\s]*$

/// finditer for TURN_FILLER_RE.
public func turnFillerREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    // The first phrase that matches as a prefix is taken, with no word-boundary
    // check and no retry; the tail check below does not try another phrase.
    // So a phrase that is a prefix of another must be listed after it: "okay"
    // before "ok". The list is not sorted by length.
    let phrases = ["acknowledged", "sounds good", "you're welcome", "you are welcome",
                   "understood", "thank you", "received",
                   "perfect", "exactly", "absolutely",
                   "thanks", "got it", "great", "noted", "okay", "sure", "ok"]
    var matched = false
    for ph in phrases {
        var j = i
        if matchWordCI(scalars, at: &j, ph) {
            i = j; matched = true; break
        }
    }
    guard matched else { return [] }
    while i < n {
        let v = scalars[i].value
        if isPythonWhitespace(scalars[i]) || v == 0x2E || v == 0x21 { i += 1 } else { break }
    }
    guard i == n else { return [] }
    return [MatchResult(start: 0, end: n, groups: [])]
}
