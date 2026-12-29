// NFKCSubset+Fold.swift
//
// The string fold over `NFKCSubset.foldScalar` (NFKCSubset.swift).

extension NFKCSubset {
    /// Folds every scalar of `input` through the compatibility subset and
    /// concatenates the (possibly multi-scalar) replacements in order.
    ///
    /// A scalar with no mapping passes through unchanged. The fold is
    /// applied scalar-by-scalar with no reordering, so it is associative
    /// over concatenation and trivially deterministic.
    static func fold(_ input: String) -> String {
        var out = String.UnicodeScalarView()
        for scalar in input.unicodeScalars {
            if let mapped = foldScalar(scalar) {
                out.append(contentsOf: mapped.unicodeScalars)
            } else {
                out.append(scalar)
            }
        }
        return String(out)
    }
}
