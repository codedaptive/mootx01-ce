// Hand-written scanner for TRANSFORM_FOLLOWUP_RE; no regex engine.

import Foundation

// MARK: - TRANSFORM_FOLLOWUP_RE  (re.IGNORECASE)
// Two alternative patterns (joined with |), both searching the text:
// Alt A: \b(adapt|convert|make|port|rewrite|translate|turn)\b[^\n]{0,120}\b(answer|code|example|function|it|that|this)\b
// Alt B: \b(answer|code|example|function|it|that|this)\b[^\n]{0,120}\b(adapt|convert|make|port|rewrite|translate|turn)\b
//
// [^\n]{0,120} means up to 120 non-newline characters.
// finditer returns non-overlapping matches.

private let transformVerbs = ["translate", "rewrite", "convert", "adapt", "port", "make", "turn"]

private let transformNouns = ["function", "example", "answer", "code", "that", "this", "it"]

/// Returns `true` if the word at `scalars[i...]` (at word boundary) matches
/// any word in `words` (case-insensitive) and ends at a word boundary.
/// Advances `i` past the match.
private func matchAnyWord(
    _ scalars: [Unicode.Scalar], at i: inout Int, _ words: [String]
) -> Bool {
    for w in words {
        var k = i
        if matchWordCI(scalars, at: &k, w) && pyWordBoundary(at: k, in: scalars) {
            i = k; return true
        }
    }
    return false
}

/// finditer for TRANSFORM_FOLLOWUP_RE.
public func transformFollowupREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    // TRANSFORM_FOLLOWUP_RE:
    //   \b(?:verb)\b[^\n]{0,120}\b(?:noun)\b
    //   | \b(?:noun)\b[^\n]{0,120}\b(?:verb)\b
    //
    // Python's regex engine is GREEDY: [^\n]{0,120} expands as far as possible,
    // then backtracks to find the LAST valid second-keyword endpoint within 120
    // non-newline chars.  A forward scan that stops at the FIRST keyword produces
    // shorter matches and leaves overlapping regions that generate extra matches.
    //
    // Correct strategy: after consuming the leading keyword, collect ALL positions
    // within [0, 120] non-newline chars where the trailing keyword ends, then pick
    // the RIGHTMOST one (greedy semantics).  Advance i to that end position.

    var results: [MatchResult] = []
    let n = scalars.count
    var i = 0

    /// Returns the greedy (rightmost) end position of a trailing keyword match
    /// within 120 non-newline chars starting at `from`, or nil if none found.
    func greedyTrailing(
        _ scalars: [Unicode.Scalar], from: Int, words: [String]
    ) -> Int? {
        let n = scalars.count
        var charsConsumed = 0
        var k = from
        var best: Int? = nil
        while k <= n && charsConsumed <= 120 {
            // A newline terminates [^\n]{0,120}.
            if k < n && scalars[k].value == 0x0A { break }
            if pyWordBoundary(at: k, in: scalars) {
                var l = k
                if matchAnyWord(scalars, at: &l, words) {
                    best = l  // keep updating — greedy finds the last valid endpoint
                }
            }
            if k < n { charsConsumed += 1 }
            k += 1
        }
        return best
    }

    while i < n {
        guard pyWordBoundary(at: i, in: scalars) else { i += 1; continue }

        // Try Alt A: verb [^\n]{0,120} noun.
        var j = i
        if matchAnyWord(scalars, at: &j, transformVerbs) {
            if let end = greedyTrailing(scalars, from: j, words: transformNouns) {
                results.append(MatchResult(start: i, end: end, groups: []))
                i = end
                continue
            }
        }

        // Try Alt B: noun [^\n]{0,120} verb.
        j = i
        if matchAnyWord(scalars, at: &j, transformNouns) {
            if let end = greedyTrailing(scalars, from: j, words: transformVerbs) {
                results.append(MatchResult(start: i, end: end, groups: []))
                i = end
                continue
            }
        }

        i += 1
    }
    return results
}
