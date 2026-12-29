import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

// MARK: - Result types

/// One mining result concept with the drawer IDs substituted for the
/// engine's raw row indices, and the intent as human-readable attribute
/// strings (e.g. "locus.kind=prose").
public struct FormalConceptResult: Sendable, Equatable {
    /// The intent: the attributes every extent row shares.
    /// Each element is a string of the form "{namespace}.{key}={value}".
    public let intent: [String]
    /// The drawer IDs of the concept's extent (the recalled drawers that
    /// carry every attribute in `intent`), in row-index ascending order.
    public let extentDrawerIDs: [String]
    /// Number of drawers in the extent: the FCA support measure.
    public let support: Int
    /// Sampled Kuznetsov stability estimate, or `nil` when the miner
    /// ran with `stabilityBudget == 0` (the default). Populated when
    /// the caller passes a miner with `stabilityBudget > 0`.
    public let stability: Double?

    public init(intent: [String], extentDrawerIDs: [String], support: Int, stability: Double? = nil) {
        self.intent = intent
        self.extentDrawerIDs = extentDrawerIDs
        self.support = support
        self.stability = stability
    }
}
