// Intent-span selection layer (distill_plus_converter.py): occurrences of a trailer value in the source.

import Foundation

// MARK: - sourceOccurrences

/// Returns code-point spans of case-insensitive whole-"word" matches of `value`
/// in `scalars`.
///
/// Mirrors Python's ``_source_occurrences``:
///   ``re.finditer(rf"(?<![\w]){re.escape(value)}(?![\w])", source, re.IGNORECASE)``
///
/// Python's `[\w]` matches Unicode word characters. The boundary checks use the
/// module-level `isPythonWordChar` (isPythonWordChar.swift), the same predicate that
/// `pyWordBoundary` uses. It matches Python's `\w` except for the combining-mark
/// divergence documented on that function.
/// The function returns `[(start, end)]` code-point spans (end is exclusive).
/// Python returns Match objects; callers only need .start(), .end(), and the
/// matched text's first character.
public func sourceOccurrences(
    scalars: [Unicode.Scalar],
    value: String
) -> [(start: Int, end: Int)] {
    let valSc = Array(value.unicodeScalars)
    let valLen = valSc.count
    let n = scalars.count
    // Bounds guard, not a security check: an empty value, or one longer than the
    // source, would make the range 0 ... (n - valLen) invalid, so both return no spans.
    guard valLen > 0, valLen <= n else { return [] }
    var results: [(Int, Int)] = []

    // Python re.IGNORECASE compares scalars using simple lowercase plus its
    // extra equivalence pairs; full casefold expansions do not match here.

    for i in 0 ... (n - valLen) {
        if i > 0 && isPythonWordChar(scalars[i - 1]) { continue }
        var matched = true
        for k in 0 ..< valLen {
            if !pyIgnoreCaseEqual(scalars[i + k], valSc[k]) { matched = false; break }
        }
        guard matched else { continue }
        let endIdx = i + valLen
        if endIdx < n && isPythonWordChar(scalars[endIdx]) { continue }
        results.append((i, endIdx))
    }
    return results
}
