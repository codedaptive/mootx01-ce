// Intent-span selection layer (distill_plus_converter.py): the trailer grammar match.

import Foundation

// MARK: - Trailer grammar helpers

/// Matches the trailer grammar `\(\*\[\s*(.*?)\s*\]\*\)` and returns the
/// range of the inner capture group (in scalars-index space).
///
/// Mirror: Python ``re.fullmatch(r"\(\*\[\s*(.*?)\s*\]\*\)", trailer, re.DOTALL)``
func matchTrailerGrammar(_ sc: [Unicode.Scalar]) -> Range<Int>? {
    let n = sc.count
    guard n >= 6 else { return nil }
    guard sc[0].value == 0x28, sc[1].value == 0x2A, sc[2].value == 0x5B else { return nil }
    guard sc[n - 3].value == 0x5D, sc[n - 2].value == 0x2A, sc[n - 1].value == 0x29 else { return nil }
    // Inner capture is sc[3..<(n-3)], untrimmed.
    return 3 ..< (n - 3)
}
