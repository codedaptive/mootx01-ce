// Hand-written scanner for TRAILER_RE; no regex engine.

import Foundation

// MARK: - TRAILER_RE
// Pattern: (?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$   (re.DOTALL)
//
// DOTALL means .* also matches \n.  Non-greedy .*? finds the leftmost (*[...]*)
// after leading whitespace.  The $ anchors to end of string.
//
// This is a search (finds first occurrence).  finditer returns 0 or 1 matches.
// The captured group ("trailer") is the entire matched span including leading \s+.
//
// Used by splitEnrichment() in splitEnrichment.swift.

/// Search for TRAILER_RE in `scalars`.  Returns the first match or `nil`.
///
/// Mirrors Python's `TRAILER_RE.search(distilled)`.
public func trailerRESearch(_ scalars: [Unicode.Scalar]) -> MatchResult? {
    // The end anchor fixes the only possible close: the final non-whitespace
    // scalar must be its ')'. Validate that suffix once, then scan forward for
    // the leftmost eligible opening. DOTALL permits every intervening scalar,
    // including newlines and other openings/closes, without further scanning.
    let n = scalars.count
    var contentEnd = n
    while contentEnd > 0 && isPythonWhitespace(scalars[contentEnd - 1]) {
        contentEnd -= 1
    }
    // Minimum: one leading space, (*[, two distinct interior spaces, and ]*).
    guard contentEnd >= 9,
          scalars[contentEnd - 3].value == 0x5D, // ]
          scalars[contentEnd - 2].value == 0x2A, // *
          scalars[contentEnd - 1].value == 0x29  // )
    else { return nil }
    let closingWhitespace = contentEnd - 4
    guard isPythonWhitespace(scalars[closingWhitespace]) else { return nil }

    for bracket in 2 ..< closingWhitespace {
        guard scalars[bracket].value == 0x5B,     // [
              scalars[bracket - 1].value == 0x2A, // *
              scalars[bracket - 2].value == 0x28, // (
              // The opening and closing \s tokens cannot consume one scalar.
              bracket + 1 < closingWhitespace,
              isPythonWhitespace(scalars[bracket + 1])
        else { continue }
        let opening = bracket - 2
        guard opening > 0 && isPythonWhitespace(scalars[opening - 1]) else { continue }

        // Walk back the leading run only for the selected opening, keeping the
        // whole search linear even with long runs and many invalid candidates.
        var matchStart = opening - 1
        while matchStart > 0 && isPythonWhitespace(scalars[matchStart - 1]) {
            matchStart -= 1
        }
        return MatchResult(
            start: matchStart,
            end: n, // The full match includes trailing \s*; the raw group does not.
            groups: [scalars[matchStart ..< contentEnd].asString()]
        )
    }
    return nil
}
