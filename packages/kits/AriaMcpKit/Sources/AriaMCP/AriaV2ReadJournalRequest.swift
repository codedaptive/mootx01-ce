import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2ReadJournalRequest: Sendable, Equatable {
    public static let defaultLimit = 10
    public static let maximumLimit = 500

    public let limit: Int
    public let before: Date?
    public let after: Date?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["limit", "before", "after", "estate_id"])
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        before = try AriaV2KnowledgeJournalRequest.date(decoder.optionalString("before"), path: "before")
        after = try AriaV2KnowledgeJournalRequest.date(decoder.optionalString("after"), path: "after")
        guard before == nil || after == nil || after! < before! else {
            throw AriaV2KnowledgeJournalRequest.invalid(path: "after", message: "Argument 'after' must be earlier than 'before'.")
        }
        estateID = try decoder.optionalUUID("estate_id")
    }
}
