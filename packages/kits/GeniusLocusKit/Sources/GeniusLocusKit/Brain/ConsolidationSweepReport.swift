
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

/// What one consolidation sweep did (§3.2 acts + §5.1 fold-ins) and the
/// D10 drift evidence it observed (fold-in candidates whose nearest vague
/// item sat beyond the D4 ceiling — the rejection counter that feeds the
/// defrag trigger).
public struct ConsolidationSweepReport: Sendable {
    public let newVagueItems: Int
    public let foldIns: Int
    public let foldInRejections: Int
    /// Items whose adjective or provenance sensitivity bitmap was promoted
    /// during the repair prologue (§D.6 #4). Zero when no under-tiered vague
    /// drawers are found.
    public let repairedItems: Int
    public var totalActs: Int { newVagueItems + foldIns }
}
