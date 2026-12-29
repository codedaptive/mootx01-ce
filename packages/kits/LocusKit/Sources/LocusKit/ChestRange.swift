import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// One chest of a room, as `Estate.chests(in:room:)` reports it: the chest
/// node, the low placement key its name encodes, and its live drawer count.
/// Never persisted; a chest's name is its only stored fact (spec § 12).
public struct ChestRange: Sendable, Equatable {
    public let chestNodeId: String
    public let lowKey: MortonKey
    public let count: Int
    public init(chestNodeId: String, lowKey: MortonKey, count: Int) {
        self.chestNodeId = chestNodeId; self.lowKey = lowKey; self.count = count
    }
}
