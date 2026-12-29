
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

/// A `contradicts` tunnel the hunter proposed this pass.
public struct ProposedContradiction: Sendable, Equatable {
    public let tunnelID: String
    public let sourceDrawerID: String
    public let targetDrawerID: String
    /// `ConflictCueKind` raw value ("negation_asymmetry", ...).
    public let cueKind: String
    public let score: Float
}
