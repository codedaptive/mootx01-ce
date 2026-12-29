// The strict decoded request of `moot_erase_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2EraseMemoryRequest: Sendable {
    public let memoryID: UUID
    public let confirmation: Bool
    public let reason: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "confirmation", "reason", "estate_id"])
        memoryID = try decoder.requireUUID("memory_id")
        confirmation = try decoder.requireBoolean("confirmation")
        guard confirmation else {
            throw AriaV2InvalidArgument(
                path: "confirmation",
                message: "Argument 'confirmation' must be true.",
                correction: "Set confirmation to the boolean true to erase a memory."
            ).jsonRPCError
        }
        reason = try decoder.optionalString("reason")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
