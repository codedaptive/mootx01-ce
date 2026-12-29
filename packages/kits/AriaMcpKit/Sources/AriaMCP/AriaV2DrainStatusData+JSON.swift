import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2DrainStatusData {
    var json: JSONValue {
        .object([
            "drains": .array(drains.map { $0.json }),
        ])
    }
}
