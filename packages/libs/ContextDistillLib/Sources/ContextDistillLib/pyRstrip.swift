// Python-semantics text helper over Unicode scalars (code-point index unit): str.rstrip().

import Foundation

/// Strips Python whitespace from the right (end) of `scalars`.
///
/// Mirrors Python: `text.rstrip()`. The whitespace set is isPythonWhitespace's,
/// which is Python's isspace() set.
public func pyRstrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar] {
    var end = scalars.count
    while end > 0 && isPythonWhitespace(scalars[end - 1]) {
        end -= 1
    }
    return Array(scalars[..<end])
}
