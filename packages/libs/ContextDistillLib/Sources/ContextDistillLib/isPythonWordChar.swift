// Python-semantics text helper over Unicode scalars (code-point index unit): the regex \w class.

import Foundation

// MARK: - Word characters (\w)

/// Returns `true` for Python regex `\w`: L*, Nd, Nl, No, or underscore.
///
/// Membership is frozen at Unicode 17.0.0 from the Python oracle, independent
/// of the Swift toolchain's Unicode data. The Alphabetic derived property is
/// not the word class: Other_Alphabetic marks and circled letters are excluded.
/// `pyWordBoundary` uses this class for `\b` transitions.
public func isPythonWordChar(_ s: Unicode.Scalar) -> Bool {
    pythonRegexWordCharacter(s)
}
