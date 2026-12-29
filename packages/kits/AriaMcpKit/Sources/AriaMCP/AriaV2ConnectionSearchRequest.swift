import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2ConnectionSearchRequest: Sendable, Equatable {
    public static let defaultLimit = 50
    public static let maximumLimit = 500

    public let memoryID: UUID
    public let relationship: String?
    public let direction: AriaV2ConnectionDirection
    public let limit: Int
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "memory_id", "relationship", "direction", "limit", "estate_id",
        ])
        memoryID = try decoder.requireUUID("memory_id")
        relationship = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("relationship"), path: "relationship")
        direction = try AriaV2KnowledgeJournalRequest.direction(decoder.optionalString("direction"))
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
