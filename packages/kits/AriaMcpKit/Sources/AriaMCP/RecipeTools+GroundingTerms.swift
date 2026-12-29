// RecipeTools+GroundingTerms.swift
// Grounding-term extraction for `moot_synthesize`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit
import LocusKit
import CognitionKit

extension RecipeTools {

    // MARK: - Grounding-term extraction

    /// Stopwords excluded from grounding-term extraction: question scaffolding
    /// and function words that would match nearly every memory and destroy the
    /// cue's selectivity. Deliberately small — an over-eager list starts
    /// eating content words. MUST stay byte-identical to Rust
    /// `GROUNDING_STOPWORDS` in recipe_tools.rs (conformance-checked there).
    private static let groundingStopwords: Set<String> = [
        "the", "and", "for", "are", "was", "were", "has", "have", "had",
        "did", "does", "not", "with", "that", "this", "from", "they",
        "their", "them", "then", "than", "there", "these", "those", "you",
        "your", "what", "when", "where", "which", "who", "whom", "why",
        "how", "will", "would", "could", "should", "about", "been", "being",
        "into", "over", "under", "after", "before", "between", "during",
        "any", "all", "each", "most", "some", "such", "can", "may", "might",
        "must", "shall", "its", "his", "her", "him", "she", "our", "out",
        "but", "per", "via", "also", "just", "only", "very", "much", "more",
    ]

    /// Extracts the distinctive grounding terms from a free-text query:
    /// alphanumeric runs, lowercased (content matching is case-insensitive),
    /// dropping stopwords and short fragments (< 3 chars unless
    /// they carry a digit — "42" or "3b" are distinctive, "at" is not),
    /// deduplicated in first-appearance order, capped at 12 terms so a pasted
    /// paragraph cannot degenerate into an unbounded OR. Deterministic pure
    /// function of the query — MUST stay behavior-identical to Rust
    /// `grounding_terms` in recipe_tools.rs.
    static func groundingTerms(from query: String) -> [String] {
        var seen = Set<String>()
        var terms: [String] = []
        for raw in query.split(whereSeparator: { !$0.isLetter && !$0.isNumber }) {
            let token = raw.lowercased()
            let hasDigit = token.contains { $0.isNumber }
            guard token.count >= 3 || hasDigit else { continue }
            guard !groundingStopwords.contains(token) else { continue }
            guard seen.insert(token).inserted else { continue }
            terms.append(token)
            if terms.count == 12 { break }
        }
        return terms
    }
}
