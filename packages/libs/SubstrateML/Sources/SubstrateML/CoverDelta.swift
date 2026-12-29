// CoverDelta.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

// MARK: - Concept cover deltas

/// One cover delta in the concept order.
///
/// `lowerIntent` is the less-specific concept's intent (concept A);
/// `addedAttributes` is `B.intent − A.intent` — the attributes the
/// more-specific concept B gains over A. The pair (A, B) is a direct
/// cover: no concept C in the emitted set has an intent strictly
/// between A.intent and B.intent.
///
/// This is NOT a logical implication. `lowerIntent` present in a row
/// does NOT guarantee `addedAttributes` is also present; rows outside
/// B's extent may carry A's attributes without carrying the delta.
public struct CoverDelta: Hashable, Codable, Sendable {
    /// The less-specific (lower) concept's intent.
    public let lowerIntent: Set<FormalAttribute>
    /// Attributes added by the more-specific concept: `B.intent − A.intent`.
    public let addedAttributes: Set<FormalAttribute>

    public init(lowerIntent: Set<FormalAttribute>, addedAttributes: Set<FormalAttribute>) {
        self.lowerIntent = lowerIntent
        self.addedAttributes = addedAttributes
    }
}
