import Foundation
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

// MARK: - Output types

/// How well the top result separates from the rest of the ranked list.
///
/// Cases match AriaMcpKit.DiscriminationLevel. This type is defined here
/// because AriaMcpKit is downstream of CognitionKit and cannot be imported.
/// Computed over the exact-search scores, not any distillation metadata.
public enum DistilledDiscriminationLevel: Sendable, Equatable {
    /// Fewer than two results — nothing to compare.
    case single
    /// Top result is clearly separated from the second (topGap >= 0.25).
    case high
    /// Partial separation — some evidence of a best hit.
    case medium
    /// Top results within epsilon — effectively unranked.
    case low
}
