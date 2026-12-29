// Python-semantics text helper over Unicode scalars (code-point index unit): str.isupper() for one scalar.

import Foundation

/// Returns `true` if `s` is an uppercase letter.
///
/// Mirrors Python: `c.isupper()` for a single character — True when the
/// character has uppercase casing.
///
/// Swift divergence: `s.properties.isUppercase` uses Unicode's Uppercase
/// derived property, which matches Python 3's `str.isupper()` for single
/// characters.
public func pyIsUpper(_ s: Unicode.Scalar) -> Bool {
    s.properties.isUppercase
}
