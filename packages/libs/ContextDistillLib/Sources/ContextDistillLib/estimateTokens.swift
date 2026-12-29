// Deterministic token estimate; mirrors estimate_tokens in distill_plus_converter.py.

import Foundation

// MARK: - Token estimation

/// Estimates the token count of `text` using the deterministic advisory formula.
///
/// Mirrors Python's `estimate_tokens`.
///
/// `text.split()` is Python's no-argument split: splits on any whitespace,
/// strips leading/trailing, never produces empty strings.  The denominator 24
/// and the UTF-8 weight 3 come from TokenCompaction v1.  Integer division
/// floors (Python `//`), matching Swift's `/` on non-negative integers.
///
/// Note: Python's `len(text.encode("utf-8"))` counts UTF-8 bytes, not code
/// points.  `len(words)` counts whitespace-separated tokens after stripping.
public func estimateTokens(_ text: String) -> Int {
    let scalars = Array(text.unicodeScalars)
    let words = pySplit(scalars)
    guard !words.isEmpty else { return 0 }
    let utf8Bytes = text.utf8.count
    let wordCount = words.count
    // Python integer floor division: (a + b + c) // d is safe for non-negatives.
    return (3 * utf8Bytes + 16 * wordCount + 12) / 24
}
