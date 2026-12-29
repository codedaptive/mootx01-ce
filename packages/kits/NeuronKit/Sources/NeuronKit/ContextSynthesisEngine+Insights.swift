// ContextSynthesisEngine+Insights.swift
//
// Rate, recommendations and key insights of `ContextSynthesisEngine` (ContextSynthesisEngine.swift).

import Foundation
import GeniusLocusKit
import LocusKit

extension ContextSynthesisEngine {
    /// Fraction of rows whose adjective-bitmap `state` is in the
    /// "currently believed" cluster. Computed via LocusKit's
    /// extension predicate `isCurrentlyBelieved` so the math stays
    /// aligned with the substrate definition.
    static func currentlyBelievedRate(rows: [Drawer]) -> Float {
        guard !rows.isEmpty else { return 0 }
        let count = rows.reduce(into: 0) { acc, row in
            if row.isCurrentlyBelieved { acc += 1 }
        }
        return Float(count) / Float(rows.count)
    }

    /// Build deterministic recommendations from the top patterns. For
    /// each pattern, emit one recommendation; if no patterns surfaced,
    /// return a single neutral string so the caller never sees an
    /// empty list when the page itself was non-empty.
    static func makeRecommendations(patterns: [String]) -> [String] {
        guard !patterns.isEmpty else {
            return ["No dominant pattern detected; consider broadening the recall frame."]
        }
        return patterns.map { "Explore further evidence about '\($0)'." }
    }

    /// First-line excerpts from up to `maxCount` provenance-admissible rows.
    ///
    /// Provenance sensitivity gate: take
    /// `maxCount` rows in stream order first, THEN drop every row whose
    /// provenance sensitivity classifies as anything but admissible. Do NOT
    /// filter first and then take — that would promote rows below the cap.
    ///
    /// The gate decides from LocusKit's `Sensitivity.failClosed(provenance:)`
    /// decode of the whole provenance word and admits normal and elevated.
    /// Any other tier, including undeclared raws (which decode as secret),
    /// contributes nothing (fail closed).
    static func makeKeyInsights(
        rows: [Drawer],
        maxCount: Int
    ) -> [String] {
        rows.prefix(maxCount).compactMap { row in
            // Fail-closed sensitivity decode: only normal and elevated pass.
            guard [.normal, .elevated].contains(Sensitivity.failClosed(provenance: row.provenance))
            else { return nil }
            // First line of content is the excerpt.
            if let nl = row.content.firstIndex(of: "\n") {
                return String(row.content[..<nl])
            }
            return row.content
        }
    }
}
