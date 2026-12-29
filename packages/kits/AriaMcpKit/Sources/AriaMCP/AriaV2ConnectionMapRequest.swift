import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2ConnectionMapRequest: Sendable, Equatable {
    public static let defaultDepth = 1
    public static let maximumDepth = 50
    public static let defaultLimit = 50
    public static let maximumLimit = 500

    public let memoryID: UUID
    public let depth: Int
    public let limit: Int
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "depth", "limit", "estate_id"])
        memoryID = try decoder.requireUUID("memory_id")
        depth = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("depth"), defaultValue: Self.defaultDepth, maximum: Self.maximumDepth, path: "depth")
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
