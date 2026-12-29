// The strict decoded request of `moot_withdraw_memory`.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

public struct AriaV2WithdrawMemoryRequest: Sendable {
    public let memoryID: UUID
    public let reason: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "reason", "estate_id"])
        memoryID = try decoder.requireUUID("memory_id")
        reason = try decoder.optionalString("reason")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
