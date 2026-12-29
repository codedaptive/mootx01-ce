// Hand-written scanner for OPERATIVE_RE; no regex engine.

import Foundation

// MARK: - OPERATIVE_RE  (re.IGNORECASE)
// Pattern: ^\s*(?:please\s+)?(?:amend|analy[sz]e|answer|check|compare|convert|
//           describe|determine|edit|explain|extract|find|identify|list|review|
//           revise|show|summarize|tell|update|verify|write)\b
// Anchored at ^.  Returns 0 or 1 match.

/// finditer for OPERATIVE_RE.
public func operativeREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    let n = scalars.count
    var i = 0
    while i < n && isPythonWhitespace(scalars[i]) { i += 1 }
    var j = i
    if matchWordCI(scalars, at: &j, "please") {
        if j < n && isPythonWhitespace(scalars[j]) {
            while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
            i = j
        }
        // If not followed by whitespace, don't consume "please".
    }
    // The operative verb list.
    // "analyze"/"analyse" — `analy[sz]e` covers both.
    let verbs = ["summarize", "determine", "identify", "describe", "analyze", "analyse",
                 "compare", "convert", "explain", "extract", "update", "review",
                 "verify", "revise", "answer", "check", "amend", "write", "find",
                 "list", "edit", "show", "tell"]
    for verb in verbs {
        var k = i
        if matchWordCI(scalars, at: &k, verb) && pyWordBoundary(at: k, in: scalars) {
            return [MatchResult(start: 0, end: k, groups: [])]
        }
    }
    return []
}
