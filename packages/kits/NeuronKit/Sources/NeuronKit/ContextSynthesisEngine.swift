// ContextSynthesisEngine.swift
//
// The pure engine behind `ContextSynthesizer` (ContextSynthesizer.swift).

import Foundation
import GeniusLocusKit
import LocusKit

/// Pure synthesis engine. Module-internal; conformance tests drive it
/// against shared vectors. No `async`, no estate handle — just the
/// drawer rows.
internal enum ContextSynthesisEngine {

    /// `maxKeyInsights` bounds the excerpted rows; the default of 3 matches
    /// the digest reading. A cue-grounded caller passes its post-rank cap so
    /// every ranked survivor is visible in the document: excerpting only the
    /// first 3 rows hides answer drawers that were ranked into the capped set.
    static func synthesize(
        page: RecallStream.Page,
        maxKeyInsights: Int = 3
    ) -> ContextDocument {
        let rows = page.rows
        if rows.isEmpty {
            return ContextDocument(
                summary: "",
                patterns: [],
                successRate: 0,
                averageReward: 0,
                recommendations: [],
                keyInsights: []
            )
        }

        let summary = makeSummary(rows: rows)
        let patterns = topPatterns(rows: rows, maxCount: 5)
        let successRate = currentlyBelievedRate(rows: rows)
        let averageReward: Float = 0 // Drawer has no reward field yet; see spec.
        let recommendations = makeRecommendations(patterns: patterns)
        let keyInsights = makeKeyInsights(
            rows: rows, maxCount: max(1, maxKeyInsights))

        return ContextDocument(
            summary: summary,
            patterns: patterns,
            successRate: successRate,
            averageReward: averageReward,
            recommendations: recommendations,
            keyInsights: keyInsights
        )
    }

    /// Build a one-line summary that names the page row count and the most
    /// frequent parent node. Stable across runs — no clocks, no randomness.
    static func makeSummary(rows: [Drawer]) -> String {
        let count = rows.count
        let topNode = mostFrequent(rows.map { $0.parentNodeId }) ?? "(no node)"
        return "\(count) drawers; dominant node \(topNode)."
    }
}
