// FormalConcept.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

/// One formal concept: a maximal `(extent, intent)` pair where every
/// row in `extent` carries every attribute in `intent`, and neither
/// side can grow without shrinking the other. Both sides are
/// materialized as sorted arrays at the boundary so output order is
/// deterministic and language-agnostic.
public struct FormalConcept: Hashable, Codable, Sendable {
    /// Rows carrying every attribute in `intent`, ascending.
    public let extent: [FormalContext.RowID]
    /// Attributes common to every row in `extent`, ascending.
    public let intent: [FormalAttribute]
    /// `extent.count`, the standard FCA support measure.
    public let support: Int
    /// Sampled Kuznetsov stability estimate. `nil` when the miner ran
    /// with `stabilityBudget == 0` (the default). Populated by `StabilityEstimator.estimate` when
    /// `stabilityBudget > 0`. Never exact Kuznetsov stability —
    /// always a sampled approximation. See docs/reference/SUBSTRATEML_SPEC.md § 5.21.
    public let stability: Double?

    public init(
        extent: [FormalContext.RowID],
        intent: [FormalAttribute],
        support: Int,
        stability: Double? = nil
    ) {
        self.extent = extent
        self.intent = intent
        self.support = support
        self.stability = stability
    }
}
