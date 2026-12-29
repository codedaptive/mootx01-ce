import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// Shared-content migration progress, reported by `moot_estate_status` when a
/// migration record exists.
public struct AriaV2SharedContentMigration: Sendable, Equatable {
    public let state: String
    public let estimatedReclaimableBytes: Int64?
    public let reclaimedBytes: Int64?
}
