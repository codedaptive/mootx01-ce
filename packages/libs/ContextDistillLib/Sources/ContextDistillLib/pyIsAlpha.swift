// Python-semantics text helper over Unicode scalars (code-point index unit): str.isalpha() for one scalar.

import Foundation

/// Returns `true` if `s` is an alphabetic Unicode scalar.
///
/// Mirrors Python: `c.isalpha()`, which is true for categories Lu, Ll, Lt, Lm
/// and Lo.
///
/// Divergence: this function tests the `Alphabetic` derived property, which
/// also includes Nl (for example U+2160 ROMAN NUMERAL ONE) and Other_Alphabetic
/// combining marks (for example U+0903, U+0345, U+05B0). Python's `isalpha()`
/// rejects all of them, so this function returns true for them.
public func pyIsAlpha(_ s: Unicode.Scalar) -> Bool {
    s.properties.isAlphabetic
}
