// Intent-atom layer (distill_plus_converter.py): normalized terms; mirrors _normalized_terms.

import Foundation

// MARK: - normalizedTerms

/// Returns stemmed, stopword-filtered terms from `text`.
///
/// Mirrors Python's ``_normalized_terms``.
public func normalizedTerms(_ text: String) -> [String] {
    let sc = Array(text.unicodeScalars)
    let lowSc = pyLower(sc)
    let matches = wordREFinditer(lowSc)
    var terms: [String] = []
    for m in matches {
        var word = scalarsToString(lowSc, m.start ..< m.end)
        if scoringStopwords.contains(word) || word.unicodeScalars.count < 2 { continue }
        for suffix in ["ing", "ed", "es", "s"] {
            if word.hasSuffix(suffix) && word.unicodeScalars.count > suffix.unicodeScalars.count + 3 {
                word = String(word.dropLast(suffix.unicodeScalars.count))
                break
            }
        }
        terms.append(word)
    }
    return terms
}
