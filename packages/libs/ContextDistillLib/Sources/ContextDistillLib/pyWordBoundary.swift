// Python-semantics text helper over Unicode scalars (code-point index unit): the regex \b assertion.

import Foundation

/// Returns `true` at a Python `\b` word boundary in `scalars` at `index`.
///
/// A `\b` is a zero-width assertion that is true when:
///   - The character at `index` is `\w` and the character at `index-1` is `\W`
///     (or `index == 0`)
///   - OR the character at `index-1` is `\w` and the character at `index` is
///     `\W` (or `index == scalars.count`)
///
/// This mirrors Python's `re` engine's `\b` semantics exactly, using
/// `isPythonWordChar` for `\w` classification.
///
/// - Parameters:
///   - index: The code-point index to test (0-based, inclusive of
///     `scalars.count` for the position after the last character).
///   - scalars: The full scalar array.
/// - Returns: `true` if a word boundary exists at `index`.
public func pyWordBoundary(at index: Int, in scalars: [Unicode.Scalar]) -> Bool {
    let prevW: Bool
    let currW: Bool
    if index > 0 {
        prevW = isPythonWordChar(scalars[index - 1])
    } else {
        prevW = false   // virtual non-word before start of string
    }
    if index < scalars.count {
        currW = isPythonWordChar(scalars[index])
    } else {
        currW = false   // virtual non-word after end of string
    }
    return prevW != currW
}
