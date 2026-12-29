// ContextDocument.swift
//
// The document `ContextSynthesizer.synthesize` (ContextSynthesizer.swift) returns.

import Foundation
import GeniusLocusKit
import LocusKit

/// Ephemeral context document produced by `ContextSynthesizer`. Per
/// spec C-9 — handed to a foundation model, never written to the
/// substrate, never persisted. Equatable for test conformance.
public struct ContextDocument: Sendable, Equatable, Codable {

    /// Short prose summary of the recalled set (one or two sentences).
    /// Deterministic — derived from the drawer content shingles, not
    /// from a model.
    public let summary: String

    /// Salient repeating patterns observed across the recalled set.
    /// Stable order: descending by occurrence, ties broken by first
    /// appearance.
    public let patterns: [String]

    /// Proportion of recalled drawers whose adjective-bitmap `state`
    /// is the "currently believed" cluster per LocusKit spec § 6.1.
    /// In [0, 1]; `Float` (f32) so conformance vectors compare exactly.
    public let successRate: Float

    /// Mean reward across the recalled set. `Drawer` has no reward field,
    /// so this is always 0.0. Kept in the public surface so adding a reward
    /// attribute later does not change callers.
    public let averageReward: Float

    /// Recommendations distilled from the page. Deterministic strings
    /// built from the dominant patterns; never invented by a model.
    public let recommendations: [String]

    /// Key insights — first-line excerpts from the highest-relevance
    /// drawers in the page, in stream order.
    public let keyInsights: [String]

    public init(
        summary: String,
        patterns: [String],
        successRate: Float,
        averageReward: Float,
        recommendations: [String],
        keyInsights: [String]
    ) {
        self.summary = summary
        self.patterns = patterns
        self.successRate = successRate
        self.averageReward = averageReward
        self.recommendations = recommendations
        self.keyInsights = keyInsights
    }
}
