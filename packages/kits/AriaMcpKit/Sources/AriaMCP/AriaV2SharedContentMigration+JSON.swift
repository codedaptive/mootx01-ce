import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2SharedContentMigration {
    var json: JSONValue {
        var value: [String: JSONValue] = ["state": .string(state)]
        if let estimated = estimatedReclaimableBytes { value["estimated_reclaimable_bytes"] = .integer(estimated) }
        if let reclaimed = reclaimedBytes { value["reclaimed_bytes"] = .integer(reclaimed) }
        return .object(value)
    }
}
