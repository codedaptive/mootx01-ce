// Python-semantics text helper over Unicode scalars (code-point index unit): str.isalnum() for one scalar.

import Foundation

// MARK: - Character predicates (str.isalnum, isalpha, isupper; regex \d)

/// Returns `true` if `s` is an alphanumeric Unicode scalar.
///
/// Mirrors Python: `c.isalnum()`, which is true for alphabetic characters and
/// for decimal, letter and other numbers.
///
/// Divergence: `isAlphabetic` is also true for Other_Alphabetic combining marks
/// (for example U+0903, U+0345, U+05B0), which Python's `isalnum()` rejects.
/// This function returns true for them.
public func pyIsAlnum(_ s: Unicode.Scalar) -> Bool {
    if s.properties.isAlphabetic { return true }
    switch s.properties.generalCategory {
    case .decimalNumber, .letterNumber, .otherNumber: return true
    default: return false
    }
}
