import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2DrainStatusEntry {
    var json: JSONValue {
        var value: [String: JSONValue] = [
            "name": .string(name),
            "state": .string(state),
            "pending": .integer(Int64(pending)),
        ]
        // Omitted rather than null: absence means the lane has no detail
        // or no rejected outcome.
        if let detail { value["detail"] = .string(detail) }
        if let rejected { value["rejected"] = .integer(Int64(rejected)) }
        return .object(value)
    }
}
