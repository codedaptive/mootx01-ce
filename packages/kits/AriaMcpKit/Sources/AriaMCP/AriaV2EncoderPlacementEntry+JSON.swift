import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2EncoderPlacementEntry {
    var json: JSONValue {
        var value: [String: JSONValue] = [
            "kind": .string(kind),
            "lane": .string(lane),
            "model_id": .string(modelID),
            "requested_unit": .string(requestedUnit),
            "unit": .string(unit),
        ]
        // Omitted when there is no reason: an encoder on its requested unit,
        // or not yet loaded, carries no `fallback_reason` key.
        if let fallbackReason { value["fallback_reason"] = .string(fallbackReason) }
        return .object(value)
    }
}
