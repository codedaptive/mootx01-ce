// The strict decoded request of `moot_confirm_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2ConfirmMemoryRequest: Sendable {
    public let memoryID: UUID
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "estate_id"])
        memoryID = try decoder.requireUUID("memory_id")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
