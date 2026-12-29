// Python-semantics text helper over Unicode scalars (code-point index unit): the regex \d class.

import Foundation

/// Returns `true` for Python regex `\d`: the decimal-digit (Nd) category.
///
/// Membership is frozen at Unicode 17.0.0 from the Python oracle, independent
/// of the Swift toolchain's Unicode data. Shape classification and list
/// markers use this regex class, not the broader Python `str.isdigit()` set.
public func pyIsDigit(_ s: Unicode.Scalar) -> Bool {
    pythonRegexDigitCharacter(s)
}
