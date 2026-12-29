// NeuronKit+QueryTokens.swift
//
// Query tokenisation helpers of `NeuronKit.queryPrecision` (QueryPrecision.swift).

import Foundation

extension NeuronKit {
    /// Stopwords and question words dropped from the query before the
    /// content-word match, so the entity + attribute words carry the signal.
    /// A small closed ASCII list — locale-free —
    /// covering the function words and interrogatives that appear in every
    /// near-duplicate and so cannot discriminate among them.
    static let stopwords: Set<String> = [
        "what", "which", "who", "whom", "whose", "where", "when", "why",
        "how", "is", "are", "was", "were", "be", "been", "the", "a", "an",
        "of", "in", "on", "at", "to", "for", "and", "or", "its", "it",
        "this", "that", "these", "those",
    ]

    /// Lowercased word tokens of `s`: maximal runs of alphanumerics,
    /// case-folded. Punctuation and whitespace are separators. Used for
    /// the coarse Jaccard floor and as the candidate membership set.
    static func wordTokens(_ s: String) -> [String] {
        s.lowercased()
            .split { !$0.isLetter && !$0.isNumber }
            .map(String.init)
    }

    /// The query's DISTINCTIVE tokens, case-folded: the tokens a precise
    /// answer must contain to be the right one among look-alikes. A token
    /// is distinctive when it carries a digit (a number — "46", "1871",
    /// "q3") or is a proper noun (its original casing has an interior or
    /// leading uppercase letter — "Versailles", "iPhone"). Common
    /// lowercase words are NOT distinctive: they appear in every
    /// near-duplicate and so cannot tell them apart. Returned case-folded
    /// to match against the candidate's folded token set.
    ///
    /// Stopwords (the `stopwords` set) are excluded BEFORE the uppercase
    /// check so sentence-initial function words ("What", "Who", "The")
    /// are not incorrectly classified as distinctive proper nouns. Only a
    /// token that is BOTH capitalised AND not in the stopword list is treated
    /// as a proper noun.
    static func distinctiveTokens(_ s: String) -> Set<String> {
        // Split the ORIGINAL string (casing preserved) so proper-noun
        // detection can see the uppercase letters.
        let rawTokens = s.split { !$0.isLetter && !$0.isNumber }.map(String.init)
        var out = Set<String>()
        for token in rawTokens {
            let lower = token.lowercased()
            // Exclude stopwords before the uppercase/digit check: sentence-
            // initial function words like "What", "Who", "The" carry an
            // uppercase letter but are NOT distinctive proper nouns. A stopword
            // can still be distinctive if it contains a digit (rare but possible).
            let hasDigit = token.contains { $0.isNumber }
            let hasUpper = token.contains { $0.isUppercase }
            let isStopword = Self.stopwords.contains(lower)
            if hasDigit || (hasUpper && !isStopword) {
                out.insert(lower)
            }
        }
        return out
    }
}
