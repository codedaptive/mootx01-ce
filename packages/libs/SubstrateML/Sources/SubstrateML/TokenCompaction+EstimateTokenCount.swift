// TokenCompaction+EstimateTokenCount.swift
//
// The token estimator of `TokenCompaction` (TokenCompaction.swift).

import Foundation

extension TokenCompaction {
    // MARK: - estimateTokenCount (§6)

    /// Approximate BPE token count of `text` on cl100k-class vocabularies
    /// for English-dominant prose. Integer fixed-point blend of the two
    /// classic estimators (bytes/4 and words*4/3), averaged and rounded:
    ///
    ///     est = (3*B + 16*W + 12) / 24     (integer division)
    ///
    /// where B = UTF-8 byte count and W = whitespace-separated word count.
    /// Chosen because dense stopword-stripped prose runs closer to one
    /// token per word than chars/4 alone predicts; the blend lands within
    /// the ±20% §6 accuracy target on the conformance corpus. Advisory
    /// only — never load-bearing. Pure integer arithmetic.
    public static func estimateTokenCount(_ text: String) -> Int64 {
        let words = text.split(whereSeparator: { $0.isWhitespace })
        guard !words.isEmpty else { return 0 }
        let bytes = Int64(text.utf8.count)
        let wordCount = Int64(words.count)
        return (3 * bytes + 16 * wordCount + 12) / 24
    }
}
