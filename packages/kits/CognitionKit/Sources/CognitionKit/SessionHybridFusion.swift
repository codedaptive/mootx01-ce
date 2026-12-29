// SessionHybridFusion.swift
//
// Post-processing engine for the "session_hybrid" named RecallShape preset.
// ShapedRecall.run() applies it after hybridRecall returns its reranked drawer
// list, before the final limit-and-project step.
//
// Two boost mechanisms:
//
//   1. TEMPORAL WINDOW BOOST: amplifies drawers whose eventTime falls within
//      the session window expressed by createdAfter/createdBefore in the
//      filter chain. Active only when the filter chain has a temporal bound.
//
//   2. SPEAKER-AWARE BOOST: amplifies drawers authored by the MCP server
//      (drawer.channel == .mcpAgent) when the query references the
//      assistant's own prior statements. Active only when a self-reference
//      pattern is detected.
//
// BOOST ORDERING:
// Each boost adds to the RRF base score 1 / (rank + 61), where rank is the
// hybridRecall position. Each boost adds at most 0.003, so the combined maximum
// is 0.006. Nothing limits the boosts to tie-breaking. With both boosts applied,
// a drawer at rank 35 scores above an unboosted drawer at rank 0. The sort does
// not enforce the evidence-first order on its own.
//
// DETERMINISM:
// Both boosts are computed purely from Drawer fields (eventTime, provenance
// bitmap decoded via channel accessor) and the static query string. No
// Date() calls inside the math. The filter-chain temporal bounds are caller-
// supplied absolute Dates. Identical inputs always produce identical ranking.

import Foundation
import LocusKit
import NeuronKit

// MARK: - SessionHybridFusion

/// Post-processing boosts for the session_hybrid recall preset.
///
/// All operations are deterministic: inputs are a closed drawer set, an
/// absolute filter chain, and a static query string. The engine never reads
/// a system clock.
enum SessionHybridFusion {

    // MARK: - Configuration

    /// Maximum score delta a temporal window boost can add to a base score.
    /// The value was chosen empirically. See the file header for how far a
    /// boost can reorder hits.
    static let temporalBoostMax: Double = 0.003

    /// Maximum score delta a speaker-aware boost can add to a base score. The
    /// two boosts are additive, so their combined maximum is 0.006.
    static let speakerBoostMax: Double = 0.003

    // MARK: - Query to cue terms

    /// Cap on the number of cue terms derived from the query. The value is
    /// `GroundedSynthesis.groundingPoolBound`, read directly. This file defines
    /// no separate bound. The hybridRecall rerank loop in NeuronKit's
    /// HybridRecallEngine costs O(|cueTerms| × |candidatePool|), and the candidate
    /// pool is already bounded at `groundingPoolBound`. Without a cap on the cue
    /// terms, a long query gives an unbounded cross product, and
    /// moot_recall_shaped reaches it. With the cap, the worst case is
    /// groundingPoolBound² = 40,000, whatever the query length.
    static let cueTermsCap = GroundedSynthesis.groundingPoolBound

    /// Convert a raw query string to bounded cue terms for the lexical rerank lane.
    ///
    /// Splits on spaces, drops empty tokens, and caps the result at `cueTermsCap`.
    ///
    /// The cue terms drive the RECENCY-SHALL-NOT-DOMINATE fallback: when the
    /// scored lane produces zero evidence-bearing hits, hybridRecall switches to
    /// lexical-dominant fusion. They are not the scored search query. That query
    /// goes through the ScoredLane's raw BM25 and vector search, which the frame
    /// limit bounds.
    ///
    /// - Parameter query: The raw query string from ShapedRecall.Input.
    /// - Returns: Up to `cueTermsCap` non-empty space-separated tokens.
    static func cueTerms(from query: String) -> [String] {
        Array(
            query
                .split(separator: " ")
                .map { String($0) }
                .filter { !$0.isEmpty }
                .prefix(cueTermsCap)
        )
    }

    // MARK: - Self-reference query detection

    /// Detect whether the query references the assistant's own prior statements.
    ///
    /// Conservative: only the clearest English self-reference patterns match.
    /// A miss is acceptable. A false positive is the worse error, because it
    /// boosts MCP-authored content for unrelated queries. The pattern set is
    /// English only and deterministic.
    static func isSelfReferenceQuery(_ query: String) -> Bool {
        let lower = query.lowercased()
        let selfReferencePatterns: [String] = [
            "what did you say",
            "you said",
            "you mentioned",
            "you told me",
            "you wrote",
            "you noted",
            "your response",
            "your answer",
            "your earlier",
            "your previous",
            "you earlier",
            "you previously",
            "you just",
            "what you said",
            "what you wrote",
            "as you said",
            "as you mentioned",
        ]
        return selfReferencePatterns.contains { lower.contains($0) }
    }
}
