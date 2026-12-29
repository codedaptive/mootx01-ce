// Python-semantics text helper over Unicode scalars (code-point index unit): str.lstrip().

import Foundation

/// Strips Python whitespace from the left (start) of `scalars`.
///
/// Mirrors Python: `text.lstrip()`. The whitespace set is isPythonWhitespace's,
/// which is Python's isspace() set.
public func pyLstrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar] {
    var start = 0
    while start < scalars.count && isPythonWhitespace(scalars[start]) {
        start += 1
    }
    return Array(scalars[start...])
}
