// AriaV2FederatedSearchRequest.swift — the moot_federated_recall request.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2FederatedSearchRequest: Sendable, Equatable {
    public let requesterEstateID: UUID?
    public let filter: String?
    public let limit: Int?
    public let ordering: String?
    public let hydrationLevel: String?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "requester_estate_id", "filter", "limit", "ordering", "hydration_level",
        ])
        requesterEstateID = try decoder.optionalUUID("requester_estate_id")
        filter = try decoder.optionalString("filter")
        ordering = try decoder.optionalString("ordering")
        hydrationLevel = try decoder.optionalString("hydration_level")
        if let value = try decoder.optionalInteger("limit") {
            guard value >= 1, value <= Int64(Int.max) else { throw AriaV2SynthesizeRequest.invalidLimit }
            limit = Int(value)
        } else {
            limit = nil
        }
    }
}
