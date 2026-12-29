import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2FactModelPlacementEntry {
    var json: JSONValue {
        var value: [String: JSONValue] = [
            "model": .string(model),
            "requested_unit": .string(requestedUnit),
            "unit": .string(unit),
        ]
        // Omitted when the model loaded on its preferred unit.
        if let fallbackReason { value["fallback_reason"] = .string(fallbackReason) }
        return .object(value)
    }
}
