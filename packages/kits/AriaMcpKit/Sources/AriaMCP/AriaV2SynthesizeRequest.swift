// AriaV2SynthesizeRequest.swift — the moot_synthesize request.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2SynthesizeRequest: Sendable, Equatable {
    public let query: String?
    public let filter: String?
    /// Wing scope, like every recall operation: nil means the whole estate;
    /// set, the candidate pool is the named wing only.
    public let wing: String?
    public let limit: Int?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["query", "filter", "wing", "limit", "estate_id"])
        query = try decoder.optionalString("query")
        filter = try decoder.optionalString("filter")
        wing = try decoder.optionalString("wing")
        if let value = try decoder.optionalInteger("limit") {
            guard value >= 1, value <= Int64(Int.max) else { throw Self.invalidLimit }
            limit = Int(value)
        } else {
            limit = nil
        }
        estateID = try decoder.optionalUUID("estate_id")
    }

    static var invalidLimit: JSONRPCError {
        AriaV2InvalidArgument(
            path: "limit", message: "Argument 'limit' must be an integer of at least 1.",
            correction: "Provide a positive integer limit.").jsonRPCError
    }
}
