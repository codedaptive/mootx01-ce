// Python-semantics text helper over Unicode scalars (code-point index unit): str.split() with no argument.

import Foundation

/// Splits `scalars` on Python's whitespace set, returning non-empty tokens.
///
/// Mirrors Python: `text.split()` (no argument).
///
/// Python's no-arg split:
///   1. Strips leading and trailing whitespace.
///   2. Splits on any run of whitespace, as isPythonWhitespace defines it
///      (the same set as Python's isspace(), including U+001C–U+001F).
///   3. Never produces empty strings.
///
/// Result: an array of scalar arrays, one per token.  Returns empty if the
/// input is all whitespace or empty.
///
/// Used by `estimateTokens` to count words, matching Python's `text.split()`.
public func pySplit(_ scalars: [Unicode.Scalar]) -> [[Unicode.Scalar]] {
    var tokens: [[Unicode.Scalar]] = []
    var current: [Unicode.Scalar] = []
    for s in scalars {
        if isPythonWhitespace(s) {
            if !current.isEmpty {
                tokens.append(current)
                current = []
            }
        } else {
            current.append(s)
        }
    }
    if !current.isEmpty { tokens.append(current) }
    return tokens
}
