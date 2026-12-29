import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2EstateMapData {
    var json: JSONValue {
        .object([
            "estate_id": .string(estateID.uuidString.lowercased()),
            "wings": .array(wings.map { wing in
                .object([
                    "name": .string(wing.name),
                    "rooms": .array(wing.rooms.map {
                        .object(["name": .string($0.name), "memory_count": .integer(Int64($0.memoryCount))])
                    }),
                ])
            }),
        ])
    }
}
