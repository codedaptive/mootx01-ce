// RecallFormula+readsSpan.swift — GeniusLocusKit

import Foundation

extension RecallFormula {
    /// Whether the formula, under its resolved `parameters`, reads the
    /// `span` column or the span order, so the plan fills the span column for
    /// every pool row. `weighted` reads it through its
    /// budget slice, `logBlend` as a similarity term, `rrf` and
    /// `rankConsensus` through the span lane rank, and the rank-utility
    /// formulas when `w_span` is positive. `raw`, `discriminative`,
    /// `lexical` and `crossRerank` never read it.
    func readsSpan(parameters: [String: Float]) -> Bool {
        switch self {
        case .weighted, .logBlend, .rrf, .rankConsensus:
            return true
        case .logAgreement, .softOr, .softAnd, .evidence:
            return (parameters["w_span"] ?? 0) > 0
        case .raw, .discriminative, .lexical, .crossRerank:
            return false
        }
    }
}
