// Python-semantics text helper over Unicode scalars (code-point index unit): str.strip().

import Foundation

/// Strips Python whitespace from both ends of `scalars`.
///
/// Mirrors Python: `text.strip()`.
public func pyStrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar] {
    let ls = pyLstrip(scalars)
    return pyRstrip(ls)
}
