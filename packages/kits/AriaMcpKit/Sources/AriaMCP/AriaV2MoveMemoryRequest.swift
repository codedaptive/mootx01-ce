// The strict decoded request of `moot_move_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2MoveMemoryRequest: Sendable {
    public let memoryID: UUID
    public let wing: String
    public let room: String
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "wing", "room", "estate_id"])
        memoryID = try decoder.requireUUID("memory_id")
        wing = try AriaV2UpdateMemoryRequest.nonEmpty(try decoder.requireString("wing"), path: "wing")
        room = try AriaV2UpdateMemoryRequest.nonEmpty(try decoder.requireString("room"), path: "room")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
