// Hand-written scanner for REVISION_MARKER_RE; no regex engine.

import Foundation

// MARK: - REVISION_MARKER_RE  (re.IGNORECASE)
// Pattern: \b(?:revised|updated|final)\s+(?:chapter\s+)?(?:outline|draft|plan|version)\b

/// finditer for REVISION_MARKER_RE.
public func revisionMarkerREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0
    while i < n {
        guard pyWordBoundary(at: i, in: scalars) else { i += 1; continue }
        var j = i
        let verbs = ["revised", "updated", "final"]
        var verbMatched = false
        for v in verbs {
            j = i
            if matchWordCI(scalars, at: &j, v) { verbMatched = true; break }
        }
        guard verbMatched else { i += 1; continue }
        guard j < n && isPythonWhitespace(scalars[j]) else { i += 1; continue }
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        var k = j
        if matchWordCI(scalars, at: &k, "chapter") {
            if k < n && isPythonWhitespace(scalars[k]) {
                while k < n && isPythonWhitespace(scalars[k]) { k += 1 }
                j = k
            }
        }
        let nouns = ["outline", "version", "draft", "plan"]
        var nounMatched = false
        for noun in nouns {
            var l = j
            if matchWordCI(scalars, at: &l, noun) {
                if pyWordBoundary(at: l, in: scalars) {
                    results.append(MatchResult(start: i, end: l, groups: []))
                    i = l; nounMatched = true; break
                }
            }
        }
        if !nounMatched { i += 1 }
    }
    return results
}
