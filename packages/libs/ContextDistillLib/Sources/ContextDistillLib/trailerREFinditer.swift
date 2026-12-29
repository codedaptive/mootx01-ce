// Hand-written scanner for TRAILER_RE; no regex engine.

import Foundation

/// finditer for TRAILER_RE.  Returns 0 or 1 matches (single `$`-anchored pattern).
public func trailerREFinditer(_ scalars: [Unicode.Scalar]) -> [MatchResult] {
    if let m = trailerRESearch(scalars) { return [m] }
    return []
}
