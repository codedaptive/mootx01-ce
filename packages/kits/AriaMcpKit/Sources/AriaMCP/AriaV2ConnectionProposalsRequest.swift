import AriaMCPWire
import Foundation
import ServingLib

/// Lists the estate's proposed connections awaiting review, of every kind.
public struct AriaV2ConnectionProposalsRequest: Sendable, Equatable {
    public static let defaultLimit = 50
    public static let maximumLimit = 500

    public let limit: Int
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["limit", "estate_id"])
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
