// Python-semantics text helper over Unicode scalars (code-point index unit): str.lower().

import Foundation

// MARK: - Case conversion

/// Applies Python's `str.lower()` to a scalar array.
///
/// Mirrors Python: `text.lower()`. Both apply full case mapping, so one scalar
/// can lower to several: U+0130 (İ) lowers to U+0069 U+0307 in each.
///
/// Divergence: Python also applies the Final_Sigma rule, so a capital sigma that
/// ends a word lowers to ς (U+03C2): "ΑΣ" lowers to "ας". Swift's `lowercased()`
/// does not apply that rule, so this function lowers a word-final Σ to σ
/// (U+03C3) and "ΑΣ" lowers to "ασ".
///
/// Converts to String, applies full lowercase mappings, and returns the resulting
/// scalars. The result can contain more scalars than the input.
public func pyLower(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar] {
    let str = scalars.asString().lowercased()
    return Array(str.unicodeScalars)
}
